#!/usr/bin/env bash
# One-shot setup on a fresh Debian/Ubuntu VPS. Usage: RD_DOMAIN=rd.example.com EMAIL=me@x.com ./setup.sh
set -euo pipefail
: "${RD_DOMAIN:?set RD_DOMAIN}"
: "${EMAIL:?set EMAIL}"
cd "$(dirname "$0")"
command -v docker >/dev/null || curl -fsSL https://get.docker.com | sh
echo "RD_DOMAIN=${RD_DOMAIN}" > .env
mkdir -p data certbot/conf certbot/www
if [ ! -f "certbot/conf/live/${RD_DOMAIN}/fullchain.pem" ]; then
  docker run --rm -p 80:80 -v "$PWD/certbot/conf:/etc/letsencrypt" certbot/certbot \
    certonly --standalone -d "${RD_DOMAIN}" -m "${EMAIL}" --agree-tos -n
fi
if command -v ufw >/dev/null; then
  ufw allow 80,443,21115,21116,21117/tcp
  ufw allow 21116/udp
fi
docker compose up -d
sleep 3
echo "Public key (set as RD_KEY secret):"
cat data/id_ed25519.pub; echo
