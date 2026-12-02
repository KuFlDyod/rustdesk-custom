# Personal RustDesk server on a Hong Kong VPS

hbbs (ID/rendezvous), hbbr (relay) and nginx (WebSocket over 443/TLS) via Docker Compose.

## 1. Deploy

Point a DNS A record (e.g. `rd.example.com`) at the VPS, then on the VPS:

```bash
git clone https://github.com/KuFlDyod/rustdesk-custom.git && cd rustdesk-custom/deploy/hk-vps
RD_DOMAIN=rd.example.com EMAIL=you@example.com ./setup.sh
```

Open in the VPS provider firewall: TCP 80, 443, 21115-21117, UDP 21116.
`setup.sh` prints the server public key (`data/id_ed25519.pub`). Keep `data/` backed up: losing it changes the key and every client must be rebuilt.

Certificate renewal: `crontab -e` -> `0 3 * * 1 /path/to/deploy/hk-vps/renew-cert.sh`

## 2. Build clients with the server baked in

GitHub repo -> Settings -> Secrets and variables -> Actions, add:

| Secret | Value |
|---|---|
| `RD_RENDEZVOUS_SERVER` | `rd.example.com` |
| `RD_RELAY_SERVER` | `rd.example.com` |
| `RD_KEY` | content of `data/id_ed25519.pub` |
| `RD_API_SERVER` | optional, `https://rd.example.com` (needed only for WebSocket/wss mode) |

Run Actions -> "Flutter Nightly Build" -> Run workflow. Android APKs are built controller-only (`RD_CONN_TYPE=outgoing`).

## 3. Client defaults in this build

- Coding defaults for new peers: AV1, true color 4:4:4, best image quality.
- Text priority (controlled side): under congestion fps is lowered before bitrate drops below 60% of the selected quality.
- Remote toolbar -> Display -> "Coding mode" switches between sharp-text and balanced presets.
- When every viewer asks for 4:4:4, the auto codec picks AV1/VP9 instead of hardware H.264/H.265.

## 4. Network tips

- Prefer direct connection over the overlay network (EasyTier/Tailscale): enable "Direct IP Access" on hosts and connect by overlay IP; the VPS is then not in the data path.
- If UDP is throttled by the ISP, enable Settings -> Network -> "Use WebSocket" (requires `RD_API_SERVER` with `https://`), traffic goes through 443/TLS.
- Relay bandwidth limits (Mbit/s): add `environment: [TOTAL_BANDWIDTH=..., SINGLE_BANDWIDTH=..., LIMIT_SPEED=...]` to the hbbr service if the VPS bandwidth is small.
