//! Smoke test: depend only on `zkb-lib` and exercise the most-used flows.
//!
//! Proves another Rust program can maintain a filesystem-backed knowledge base
//! through the library facade alone — no direct dependencies on zkb-core /
//! zkb-storage / zkb-ops.

use zkb_lib::Zkb;
use zkb_lib::actions;

fn main() -> Result<(), zkb_lib::Error> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();

    println!("→ creating tenant 'demo' under {}", root.display());
    actions::tenant_create(actions::TenantCreateArgs {
        name: "demo".into(),
        description: Some("smoke test KB".into()),
        root: Some(root.into()),
    })?;

    let mut zkb = Zkb::open_tenant(Some(root), "demo")?;

    println!("→ creating note via Zkb wrapper");
    let n1 = zkb.create_note("Attention", "Self-attention links to [[transformer]]")?;
    println!("  created: {}", n1.meta.slug);

    println!("→ creating note via actions::note_create");
    let out = actions::note_create(
        zkb.vault(),
        actions::NoteCreateArgs {
            title: "Transformer".into(),
            content: "Built on [[attention]]. Atomic.".into(),
            note_type: Some("permanent".into()),
            tags: vec!["ai".into(), "nlp".into()],
            ..Default::default()
        },
    )?;
    println!("  created slug={} (warnings: {:?})", out.slug, out.warnings);

    println!("→ search 'attention'");
    let hits = actions::search(
        zkb.vault(),
        actions::SearchArgs {
            query: "attention".into(),
            title_only: false,
            tag: None,
            limit: 10,
            offset: 0,
        },
    )?;
    for h in &hits.hits {
        println!("  {} ({:.3}) — {}", h.slug, h.score, h.title);
    }

    println!("→ apply built-in template 'meeting-notes'");
    let mut vars = std::collections::HashMap::new();
    vars.insert("attendees".to_string(), "Alice, Bob".to_string());
    let applied = actions::template_apply(
        zkb.vault(),
        actions::TemplateApplyArgs {
            template: "meeting-notes".into(),
            title: "Q3 review".into(),
            vars,
            note_type: None,
        },
    )?;
    println!(
        "  created slug={} from {} template",
        applied.note.slug, applied.template_source
    );

    println!("→ list templates");
    let templates = actions::template_list(zkb.vault())?;
    println!("  {} templates total", templates.templates.len());

    println!("→ health");
    let h = actions::health(zkb.vault(), actions::HealthArgs { score_only: false })?;
    println!("  score: {}", h.score);

    println!("→ note_get on the first note");
    let g = actions::note_get(
        zkb.vault(),
        actions::NoteGetArgs {
            identifier: "attention".into(),
        },
    )?;
    println!(
        "  retrieved: {} (id={}, type={})",
        g.title, g.id, g.note_type
    );

    println!("→ backlinks for 'transformer'");
    let bl = actions::backlinks(
        zkb.vault(),
        actions::BacklinksArgs {
            identifier: "transformer".into(),
        },
    )?;
    println!("  {} incoming wikilinks", bl.backlinks.len());

    println!("→ graph orphans");
    let orphans = actions::graph_orphans(zkb.vault())?;
    println!("  {} orphan notes", orphans.orphans.len());

    println!("→ promote 'attention' to permanent (no-op since already permanent → expect error)");
    let promote_attempt = actions::promote(
        zkb.vault(),
        actions::PromoteArgs {
            identifier: "attention".into(),
            to: "permanent".into(),
            context: None,
        },
    );
    match promote_attempt {
        Ok(p) => println!("  promoted {} → {}", p.from_type, p.to_type),
        Err(e) => println!("  expected error: {}", e),
    }

    println!("→ stats");
    let s = actions::stats(zkb.vault())?;
    println!(
        "  notes={} links={} tags={}",
        s.stats.note_count, s.stats.link_count, s.stats.tag_count
    );

    println!("→ tag list");
    let tags = actions::tag_list(zkb.vault(), actions::TagListArgs::default())?;
    println!("  {} tags", tags.tags.len());

    println!("→ daily note (create-if-missing)");
    let d = actions::daily(
        zkb.vault(),
        actions::DailyArgs {
            create: true,
            ..Default::default()
        },
    )?;
    if let Some(daily) = d.daily {
        println!("  daily slug={}, title={}", daily.slug, daily.title);
    }

    println!("→ synthesize_agenda");
    let agenda = actions::synthesize_agenda(zkb.vault())?;
    println!(
        "  gaps={} transitive={} dangling={}",
        agenda.agenda.gaps.len(),
        agenda.agenda.transitive.len(),
        agenda.agenda.exploration_opportunities.len(),
    );

    println!("→ backend-agnostic read via the Storage trait");
    use zkb_lib::zkb_core::{NoteQuery, NoteRepository, SearchIndex};
    let storage = zkb.storage();
    let summaries = storage.list(&NoteQuery {
        limit: 50,
        ..Default::default()
    })?;
    println!("  storage.list -> {} notes", summaries.len());
    let trait_hits = storage.search("attention", 10, 0)?;
    println!("  storage.search('attention') -> {} hits", trait_hits.len());

    println!("→ type-state write session (compile-time lock proof)");
    {
        let read = zkb.vault().read_session();
        let write = read.upgrade()?; // acquires <vault>/.zkb/vault.lock
        // Within this scope, `write` is compile-time evidence the lock is held.
        let _back_to_read = write.downgrade();
        // Lock released; another acquire works.
        let _w = zkb.vault().lock_for_write()?;
    }
    println!("  upgrade → downgrade round-trip OK");

    let _ = zkb.vault_mut();
    println!("\nlib_consumer smoke OK ✓");
    Ok(())
}
