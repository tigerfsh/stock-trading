#!/usr/bin/env bash
set -euo pipefail

DB_PATH="${1:-storage/app/database.sqlite}"
BACKUP_DIR="${2:-storage/backups}"
RETENTION_DAYS="${RETENTION_DAYS:-14}"
STAMP="$(date +%Y%m%d-%H%M%S)"
mkdir -p "$BACKUP_DIR"

python3 - "$DB_PATH" "$BACKUP_DIR/app-$STAMP.sqlite" <<'PY'
import sqlite3
import sys

source, target = sys.argv[1], sys.argv[2]
src = sqlite3.connect(source)
dst = sqlite3.connect(target)
try:
    src.backup(dst)
finally:
    dst.close()
    src.close()
print(target)
PY

find "$BACKUP_DIR" -type f -name 'app-*.sqlite' -mtime "+$RETENTION_DAYS" -delete
echo "backup complete: $BACKUP_DIR/app-$STAMP.sqlite"
