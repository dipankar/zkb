# Backup and Restore

zkb supports backing up and restoring knowledge bases to S3-compatible storage (AWS S3, MinIO, Backblaze B2, etc.).

## Prerequisites

Backup commands require:
- A tenant specified with `-T`
- S3 credentials configured via environment variables or AWS config

### S3 Credentials

```bash
# Standard AWS environment variables
export AWS_ACCESS_KEY_ID=your-access-key
export AWS_SECRET_ACCESS_KEY=your-secret-key
export AWS_REGION=us-east-1

# Or use AWS profiles
export AWS_PROFILE=my-profile
```

## Creating a Backup

```bash
# Backup to S3 bucket
zkb -T my-kb backup create --s3-bucket my-backups

# With key prefix (organizes backups in a folder)
zkb -T my-kb backup create --s3-bucket my-backups --s3-prefix zkb-backups/

# With custom region
zkb -T my-kb backup create --s3-bucket my-backups --s3-region eu-west-1

# With custom S3 endpoint (MinIO, Backblaze, etc.)
zkb -T my-kb backup create --s3-bucket my-backups \
  --s3-endpoint http://localhost:9000
```

### What Gets Backed Up
- The SQLite database (`zkb.db`) containing all notes, links, tags, and metadata
- The file is compressed with Zstandard before upload
- Backup filename includes tenant name and timestamp

## Listing Backups

```bash
# List available backups
zkb -T my-kb backup list --s3-bucket my-backups

# With prefix
zkb -T my-kb backup list --s3-bucket my-backups --s3-prefix zkb-backups/

# With custom endpoint
zkb -T my-kb backup list --s3-bucket my-backups \
  --s3-endpoint http://localhost:9000

# With custom region
zkb -T my-kb backup list --s3-bucket my-backups --s3-region eu-west-1
```

## Restoring from Backup

```bash
# Restore from S3 URL
zkb -T my-kb backup restore --from s3://my-backups/path/to/backup.db.zst

# With custom endpoint
zkb -T my-kb backup restore \
  --from s3://my-backups/zkb-backups/my-kb-2026-04-01T120000.db.zst \
  --s3-endpoint http://localhost:9000

# With custom region
zkb -T my-kb backup restore \
  --from s3://my-backups/backup.db.zst \
  --s3-region eu-west-1
```

### Restore Behavior
- Downloads and decompresses the backup file
- Replaces the current tenant's database
- The tenant must already exist (use `zkb tenant create` first if needed)

## S3-Compatible Services

### AWS S3

```bash
export AWS_ACCESS_KEY_ID=...
export AWS_SECRET_ACCESS_KEY=...

zkb -T my-kb backup create --s3-bucket my-bucket --s3-region us-east-1
```

### MinIO (Self-Hosted)

```bash
export AWS_ACCESS_KEY_ID=minioadmin
export AWS_SECRET_ACCESS_KEY=minioadmin

zkb -T my-kb backup create \
  --s3-bucket zkb-backups \
  --s3-endpoint http://localhost:9000
```

### Backblaze B2

```bash
export AWS_ACCESS_KEY_ID=your-b2-key-id
export AWS_SECRET_ACCESS_KEY=your-b2-app-key

zkb -T my-kb backup create \
  --s3-bucket your-b2-bucket \
  --s3-endpoint https://s3.us-west-002.backblazeb2.com \
  --s3-region us-west-002
```

## Workflow Examples

### Regular Backup Schedule

```bash
# Backup all tenants
for tenant in $(zkb -o json tenant list | jq -r '.[].name'); do
  zkb -T "$tenant" backup create --s3-bucket zkb-backups --s3-prefix "$tenant/"
done
```

### Disaster Recovery

```bash
# 1. Create tenant on new machine
zkb tenant create my-kb --description "Restored knowledge base"

# 2. List available backups
zkb -T my-kb backup list --s3-bucket my-backups --s3-prefix my-kb/

# 3. Restore the latest backup
zkb -T my-kb backup restore --from s3://my-backups/my-kb/latest.db.zst
```

### Migration Between Machines

```bash
# On source machine
zkb -T my-kb backup create --s3-bucket transfer-bucket

# On destination machine
zkb tenant create my-kb
zkb -T my-kb backup restore --from s3://transfer-bucket/my-kb-backup.db.zst
```

## JSON Output

```bash
zkb -T my-kb -o json backup list --s3-bucket my-backups
zkb -T my-kb -o json backup create --s3-bucket my-backups
```

## Tips

1. **Regular Backups**: Schedule daily or weekly backups for important knowledge bases
2. **Use Prefixes**: Organize backups by tenant name using `--s3-prefix`
3. **Test Restores**: Periodically verify backups by restoring to a test tenant
4. **Multiple Destinations**: Back up to different S3 buckets for redundancy
5. **Lifecycle Policies**: Set S3 lifecycle rules to auto-delete old backups
