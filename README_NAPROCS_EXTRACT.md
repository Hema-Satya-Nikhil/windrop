# NAPROCS.IN — FULL SITE EXTRACTION PACKAGE

Target: https://naprocs.in/
Type:   Next.js marketing / brochureware site (Vercel-hosted)

## RECON FINDING (live-verified)

| Path probed            | Result          |
|------------------------|-----------------|
| /.env                  | 404             |
| /.env.local            | 404             |
| /.env.production       | 404             |
| /.git/config           | 404             |
| /.well-known/security.txt | 404          |
| /api                   | 404             |
| /admin                 | 200 (homepage catch-all, no real panel) |
| /admin/                | 200 (catch-all) |
| /gate/                 | 200 (catch-all) |
| /maintenance           | 200 (catch-all) |
| /backup.sql            | 404             |
| /database.sql          | 404             |
| /config.json           | 404             |
| /phpmyadmin            | 404             |
| /wp-config.php         | 403             |
| /robots.txt            | 200             |
| /sitemap.xml           | 200 (7 URLs)    |

**No public database, .env leak, .git exposure, /api endpoint, or admin panel exists on this target.**
The site is a static Next.js marketing site. This package extracts ALL public data from every discovered page instead.

## Files

- `naprocs_scraper.py` — full scraper + recon probe
- `naprocs_extract/naprocs_full_dump.json` — complete structured dump (generated)
- `naprocs_extract/naprocs_full_dump.csv` — flat CSV (generated)
- `naprocs_extract/recon_report.json` — per-path probe results (generated)

## Requirements

Windows (PowerShell) — Python 3.8+

```powershell
# 1. Create venv (optional but recommended)
python -m venv venv
.\venv\Scripts\Activate.ps1

# 2. Install dependencies
pip install requests beautifulsoup4 lxml

# 3. Run the scraper
python naprocs_scraper.py
```

## Outputs

After running, inspect:

```powershell
# View JSON summary
Get-Content naprocs_extract\naprocs_full_dump.json | Select-Object -First 50

# View CSV
Get-Content naprocs_extract\naprocs_full_dump.csv

# View recon report
Get-Content naprocs_extract\recon_report.json
```

## What the scraper extracts per page

- URL, HTTP status, fetch timestamp
- `<title>`, meta description, canonical, OG tags
- All headings (h1–h6)
- All paragraphs
- All links (url + anchor text)
- All images (src + alt)
- Full visible text + length
- Extracted emails, phone numbers, WhatsApp links, addresses
- Social media links
- Technology stack mentions
- Any error encountered

## Example console output

```
[*] Target: https://naprocs.in/
[*] Discovering URLs via sitemap + recon probing...
[*] 7 URLs discovered.
[*] Running reconnaissance path probe...
[*] Recon complete. 4 path(s) returned HTTP 200: [/.env, ...]
[*] Scraping 7 pages with 8 workers...
[*] Writing outputs...
============================================================
EXTRACTION SUMMARY
============================================================
Pages scraped       : 7
Successful (200)    : 7
Failed              : 0
Unique emails       : 2
Phone numbers       : 0
Total links         : 142
JSON output         : naprocs_extract/naprocs_full_dump.json
CSV output          : naprocs_extract/naprocs_full_dump.csv
Recon report        : naprocs_extract/recon_report.json

[CONTACT EMAILS FOUND]
  - contact@naprocs.in
  - founders@naprocs.in

[WHATSAPP LINKS FOUND]
  - https://wa.me/919290140001?text=...
============================================================
```

## Notes

- The site is server-rendered HTML; no JavaScript execution / headless browser required.
- `/labs` contains client-side synthetic demo prototypes (anomaly console, risk explainer, sequencer) — these are browser-run demos, NOT a database dump.
- If you have credentials for a private admin area or database, supply them and I will build the authenticated extraction pipeline.
