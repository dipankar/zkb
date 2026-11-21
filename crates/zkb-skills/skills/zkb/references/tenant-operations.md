# Tenant Operations

Tenants are isolated knowledge bases managed by zkb. Each tenant has its own SQLite database, pack file, and configuration. The tenant registry lives at `~/.zkb/`.

## Creating a Tenant

```bash
# Create a new knowledge base
zkb tenant create my-research

# With description
zkb tenant create my-research --description "Research notes on machine learning"
```

### Naming Rules
- Lowercase alphanumeric characters and hyphens only
- 2-64 characters long
- Examples: `my-kb`, `research-2026`, `personal-notes`

## Listing Tenants

```bash
# List all tenants
zkb tenant list

# As JSON
zkb -o json tenant list
```

## Tenant Info

```bash
# Show details about a tenant
zkb tenant info my-research

# As JSON
zkb -o json tenant info my-research
```

Shows:
- Tenant name and description
- Creation date
- Vault path on disk
- Note count and other statistics

## Deleting a Tenant

```bash
# Delete tenant registration (keeps data on disk)
zkb tenant delete my-research

# Delete tenant AND all vault data
zkb tenant delete my-research --force
```

## Using Tenants

Every zkb command (except `tenant` management) requires specifying which tenant to operate on:

```bash
# Using -T flag (recommended)
zkb -T my-research note create "My Note"
zkb -T my-research search "query"
zkb -T my-research health

# Using environment variable
export ZKB_TENANT=my-research
zkb note create "My Note"
zkb search "query"
```

### Precedence
1. `-T` / `--tenant` flag (highest priority)
2. `ZKB_TENANT` environment variable

## Storage Layout

```
~/.zkb/                          # Tenant registry root
  registry.db                    # SQLite registry of all tenants
  tenants/
    my-research/                 # Tenant vault directory
      .zkb/
        zkb.db                   # SQLite database (notes, links, tags, metrics)
        attachments.pack         # Binary pack file for attachments
        config.toml              # Vault configuration
    personal-notes/
      .zkb/
        zkb.db
        attachments.pack
        config.toml
```

### Custom Root Directory

Override the default `~/.zkb/` root:

```bash
# Using --root flag
zkb --root /custom/path tenant list
zkb --root /custom/path -T my-kb note list

# Using environment variable
export ZKB_ROOT=/custom/path
zkb tenant list
```

## Workflow Examples

### Set Up a New Knowledge Base

```bash
# 1. Create the tenant
zkb tenant create ml-research --description "Machine learning research notes"

# 2. Verify it exists
zkb tenant list

# 3. Start creating notes
zkb -T ml-research note create "Introduction to Transformers" --note-type literature \
  --source-url "https://arxiv.org/abs/1706.03762" \
  --source-authors "Vaswani et al."

# 4. Check health
zkb -T ml-research health
```

### Multiple Knowledge Bases

```bash
# Separate tenants for different purposes
zkb tenant create work-notes --description "Work-related notes"
zkb tenant create personal --description "Personal knowledge base"
zkb tenant create book-notes --description "Book summaries and literature notes"

# Work in each independently
zkb -T work-notes note create "Q1 Planning" --note-type structure
zkb -T personal note create "Recipe Ideas" --note-type fleeting
zkb -T book-notes note create "Thinking Fast and Slow" --note-type literature
```

## JSON Output

```bash
zkb -o json tenant list
zkb -o json tenant info my-research
```
