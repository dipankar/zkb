# backup

Backup and restore your knowledge base.

## Synopsis

```bash
zkb backup <SUBCOMMAND>
```

## Subcommands

- [create](#create) - Create a backup
- [restore](#restore) - Restore from a backup
- [list](#list) - List available backups

---

## create

Create a backup of the vault or a specific tenant.

### Synopsis

```bash
zkb backup create [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `-T, --tenant <TENANT>` | Back up a specific tenant only |
| `--dest <PATH>` | Local destination path for the backup file |
| `--s3-bucket <BUCKET>` | S3 bucket name for remote backup |
| `--s3-prefix <PREFIX>` | S3 key prefix (folder path) |
| `--s3-region <REGION>` | AWS region for the S3 bucket |

### Description

Creates a complete backup of your vault, including all notes, links, tags, templates, attachments, and configuration. Backups can be stored locally or uploaded directly to S3.

### Examples

```bash
# Create a local backup
zkb backup create --dest ./backups/

# Back up a specific tenant
zkb backup create -T my-kb --dest ./backups/

# Back up to S3
zkb backup create --s3-bucket my-backups --s3-prefix zkb/daily

# Back up to S3 with region
zkb backup create --s3-bucket my-backups --s3-prefix zkb/daily --s3-region us-west-2

# Back up a specific tenant to S3
zkb backup create -T research --s3-bucket my-backups --s3-prefix zkb/research
```

### Output

```
Creating backup...
Backing up notes: 156
Backing up links: 423
Backing up attachments: 12
Backing up templates: 5

Backup created: ./backups/zkb-backup-2024-01-15T103000Z.tar.zst
Size: 4.2 MB
```

### JSON Output

```bash
zkb --output json backup create --dest ./backups/
```

```json
{
  "success": true,
  "data": {
    "path": "./backups/zkb-backup-2024-01-15T103000Z.tar.zst",
    "size_bytes": 4404019,
    "notes": 156,
    "links": 423,
    "attachments": 12,
    "created_at": "2024-01-15T10:30:00Z"
  }
}
```

---

## restore

Restore a vault or tenant from a backup.

### Synopsis

```bash
zkb backup restore <SOURCE> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<SOURCE>` | Path to backup file or S3 URI |

### Options

| Option | Description |
|--------|-------------|
| `-T, --tenant <TENANT>` | Restore into a specific tenant |
| `--s3-bucket <BUCKET>` | S3 bucket name (if source is an S3 key) |
| `--s3-region <REGION>` | AWS region for the S3 bucket |
| `--force` | Overwrite existing data without confirmation |

### Description

Restores a vault from a previously created backup. By default, the restore will prompt for confirmation if it would overwrite existing data.

### Examples

```bash
# Restore from local file
zkb backup restore ./backups/zkb-backup-2024-01-15T103000Z.tar.zst

# Restore into a specific tenant
zkb backup restore ./backups/my-kb-backup.tar.zst -T my-kb

# Restore from S3
zkb backup restore zkb/daily/zkb-backup-2024-01-15T103000Z.tar.zst \
  --s3-bucket my-backups --s3-region us-west-2

# Force overwrite
zkb backup restore ./backups/zkb-backup.tar.zst --force
```

### Output

```
Restoring from: ./backups/zkb-backup-2024-01-15T103000Z.tar.zst

Restored:
  Notes:       156
  Links:       423
  Attachments:  12
  Templates:     5

Restore complete.
```

!!! warning
    Restoring a backup will overwrite existing data in the target vault or tenant. Always create a backup of your current state before restoring.

---

## list

List available backups.

### Synopsis

```bash
zkb backup list [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--dest <PATH>` | Local directory to scan for backups |
| `--s3-bucket <BUCKET>` | S3 bucket to list backups from |
| `--s3-prefix <PREFIX>` | S3 key prefix to filter by |
| `--s3-region <REGION>` | AWS region for the S3 bucket |

### Examples

```bash
# List local backups
zkb backup list --dest ./backups/

# List S3 backups
zkb backup list --s3-bucket my-backups --s3-prefix zkb/

# List S3 backups with region
zkb backup list --s3-bucket my-backups --s3-prefix zkb/ --s3-region us-west-2
```

### Output

```
Available Backups
=================

FILE                                          SIZE       DATE
zkb-backup-2024-01-15T103000Z.tar.zst        4.2 MB     2024-01-15
zkb-backup-2024-01-14T103000Z.tar.zst        4.1 MB     2024-01-14
zkb-backup-2024-01-13T103000Z.tar.zst        3.9 MB     2024-01-13

3 backups found
```

### JSON Output

```bash
zkb --output json backup list --dest ./backups/
```

```json
{
  "success": true,
  "data": [
    {
      "filename": "zkb-backup-2024-01-15T103000Z.tar.zst",
      "size_bytes": 4404019,
      "created_at": "2024-01-15T10:30:00Z"
    }
  ]
}
```

---

## Backup Strategy

### Daily Local Backups

```bash
# Add to crontab
0 2 * * * zkb backup create --dest /backups/zkb/
```

### Weekly S3 Backups

```bash
# Add to crontab
0 3 * * 0 zkb backup create --s3-bucket my-backups --s3-prefix zkb/weekly
```

### Before Major Changes

```bash
# Back up before a bulk import
zkb backup create --dest ./backups/
zkb -T my-kb import ./new-notes/
```

---

## See Also

- [tenant](tenant.md) - Tenant management
- [init](server.md#init) - Initialize a vault
