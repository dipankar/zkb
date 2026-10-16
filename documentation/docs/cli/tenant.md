# tenant

Tenant management for creating and managing isolated knowledge bases within a single vault.

## Synopsis

```bash
zkb tenant <SUBCOMMAND>
```

## Subcommands

- [create](#create) - Create a new tenant
- [list](#list) - List all tenants
- [info](#info) - Show tenant details
- [delete](#delete) - Delete a tenant

---

## create

Create a new tenant (isolated knowledge base).

### Synopsis

```bash
zkb tenant create <NAME> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<NAME>` | Tenant name (used with `-T` flag) |

### Options

| Option | Description |
|--------|-------------|
| `--description <TEXT>` | Description of the tenant |

### Examples

```bash
# Create a tenant
zkb tenant create my-kb

# Create with description
zkb tenant create work-notes --description "Work-related knowledge base"

# Create a research tenant
zkb tenant create research --description "Academic research notes"
```

### Output

```
Created tenant "my-kb"
```

### JSON Output

```bash
zkb --output json tenant create my-kb
```

```json
{
  "success": true,
  "data": {
    "name": "my-kb",
    "description": null,
    "created_at": "2024-01-15T10:30:00Z"
  }
}
```

---

## list

List all tenants in the vault.

### Synopsis

```bash
zkb tenant list
```

### Examples

```bash
# List all tenants
zkb tenant list

# JSON output
zkb --output json tenant list
```

### Output

```
TENANT              NOTES    CREATED
my-kb               156      2024-01-15
work-notes           42      2024-02-01
research             23      2024-03-10
```

### JSON Output

```bash
zkb --output json tenant list
```

```json
{
  "success": true,
  "data": [
    {
      "name": "my-kb",
      "note_count": 156,
      "created_at": "2024-01-15T10:30:00Z"
    },
    {
      "name": "work-notes",
      "note_count": 42,
      "created_at": "2024-02-01T09:00:00Z"
    }
  ]
}
```

---

## info

Show detailed information about a tenant.

### Synopsis

```bash
zkb tenant info <NAME>
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<NAME>` | Tenant name |

### Examples

```bash
# Show tenant info
zkb tenant info my-kb

# JSON output
zkb --output json tenant info my-kb
```

### Output

```
Tenant: my-kb

Description:  Personal knowledge base
Created:      2024-01-15T10:30:00Z

Notes:        156
Links:        423
Tags:          28
Templates:      5

By Type:
  permanent:    89
  fleeting:     23
  literature:   31
  structure:    13
```

### JSON Output

```bash
zkb --output json tenant info my-kb
```

```json
{
  "success": true,
  "data": {
    "name": "my-kb",
    "description": "Personal knowledge base",
    "created_at": "2024-01-15T10:30:00Z",
    "note_count": 156,
    "link_count": 423,
    "tag_count": 28,
    "template_count": 5
  }
}
```

---

## delete

Delete a tenant and all its data.

### Synopsis

```bash
zkb tenant delete <NAME> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<NAME>` | Tenant name |

### Options

| Option | Description |
|--------|-------------|
| `--force` | Skip confirmation prompt |

### Examples

```bash
# Delete with confirmation
zkb tenant delete old-kb

# Delete without confirmation
zkb tenant delete old-kb --force
```

### Output

```
Are you sure you want to delete tenant "old-kb" and all its data? [y/N] y
Deleted tenant "old-kb"
```

!!! warning
    Deleting a tenant permanently removes all notes, links, tags, templates, and attachments associated with it. This cannot be undone.

---

## See Also

- [init](server.md#init) - Initialize a vault
- [stats](server.md#stats) - Vault statistics
- [backup](backup.md) - Backup and restore
