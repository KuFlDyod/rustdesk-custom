#!/usr/bin/env bash
# Add to crontab: 0 3 * * 1 /path/to/renew-cert.sh
set -euo pipefail
cd "$(dirname "$0")"
docker run --rm -v "$PWD/certbot/conf:/etc/letsencrypt" -v "$PWD/certbot/www:/var/www/certbot" \
  certbot/certbot renew --webroot -w /var/www/certbot -q
docker compose exec nginx nginx -s reload
