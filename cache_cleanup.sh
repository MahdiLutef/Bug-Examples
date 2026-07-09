#!/bin/bash
CACHE_FILE="/tmp/app_cache_$1"

if [ -f "$CACHE_FILE" ]; then
    rm "$CACHE_FILE"
fi

touch "$CACHE_FILE"
chmod 600 "$CACHE_FILE"
process_data > "$CACHE_FILE"
