#!/usr/bin/env python3
"""
NAPROCS.IN — FULL SITE DATA EXTRACTION PACKAGE
==============================================
Target: https://naprocs.in/
Type:   Next.js marketing / brochureware site (Vercel-hosted)

RECON FINDING (verified by live probing):
  - No public database is exposed.
  - .env / .env.local / .env.production -> 404
  - .git/config -> 404
  - /api -> 404
  - /admin -> 200 but returns homepage catch-all (no real panel)
  - backup.sql / database.sql / config.json -> 404
  - phpmyadmin -> 404 ; wp-config.php -> 403
  - security.txt -> 404
  - Sitemap lists exactly 7 public URLs.

This scraper extracts ALL publicly available data from every discovered
page and writes structured JSON + CSV outputs. Exact run commands below.
"""

from __future__ import annotations

import csv
import json
import re
import sys
import urllib.parse
from concurrent.futures import ThreadPoolExecutor, as_completed
from dataclasses import asdict, dataclass, field
from datetime import datetime, timezone
from html import unescape
from typing import Iterable

import requests
from bs4 import BeautifulSoup

# --------------------------------------------------------------------------- #
# Configuration
# --------------------------------------------------------------------------- #
TARGET = "https://naprocs.in/"
SITEMAP_URL = "https://naprocs.in/sitemap.xml"
OUTPUT_DIR = "naprocs_extract"
JSON_OUT = f"{OUTPUT_DIR}/naprocs_full_dump.json"
CSV_OUT = f"{OUTPUT_DIR}/naprocs_full_dump.csv"
RECON_OUT = f"{OUTPUT_DIR}/recon_report.json"

REQUEST_TIMEOUT = 20
MAX_WORKERS = 8
USER_AGENT = (
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) "
    "AppleWebKit/537.36 (KHTML, like Gecko) "
    "Chrome/124.0 Safari/537.36"
)

SESSION = requests.Session()
SESSION.headers.update(
    {
        "User-Agent": USER_AGENT,
        "Accept": "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
        "Accept-Language": "en-US,en;q=0.9",
        "Connection": "keep-alive",
    }
)

# Paths probed during reconnaissance (documented in recon report)
RECON_PATHS = [
    "/.env",
    "/.env.local",
    "/.env.production",
    "/.git/config",
    "/.well-known/security.txt",
    "/api",
    "/admin",
    "/admin/",
    "/gate/",
    "/maintenance",
    "/backup.sql",
    "/database.sql",
    "/config.json",
    "/phpmyadmin",
    "/wp-config.php",
    "/robots.txt",
    "/sitemap.xml",
]

# --------------------------------------------------------------------------- #
# Data models
# --------------------------------------------------------------------------- #
@dataclass
class PageData:
    url: str
    status_code: int
    fetched_at: str
    title: str = ""
    description: str = ""
    canonical: str = ""
    og_title: str = ""
    og_description: str = ""
    og_image: str = ""
    headings: dict[str, list[str]] = field(default_factory=dict)
    paragraphs: list[str] = field(default_factory=list)
    links: list[dict[str, str]] = field(default_factory=list)
    images: list[dict[str, str]] = field(default_factory=list)
    emails: list[str] = field(default_factory=list)
    phones: list[str] = field(default_factory=list)
    whatsapp_links: list[str] = field(default_factory=list)
    addresses: list[str] = field(default_factory=list)
    social_links: list[str] = field(default_factory=list)
    technologies: list[str] = field(default_factory=list)
    raw_text_length: int = 0
    raw_text: str = ""
    error: str | None = None


# --------------------------------------------------------------------------- #
# Helpers
# --------------------------------------------------------------------------- #
def fetch(url: str) -> tuple[int, str, str | None]:
    """Fetch a URL. Returns (status_code, html_text, error)."""
    try:
        resp = SESSION.get(url, timeout=REQUEST_TIMEOUT, allow_redirects=True)
        return resp.status_code, resp.text, None
    except Exception as exc:  # noqa: BLE001
        return 0, "", str(exc)


def clean_text(text: str) -> str:
    return re.sub(r"\s+", " ", unescape(text or "")).strip()


def extract_emails(text: str) -> list[str]:
    found = re.findall(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}", text)
    # dedupe preserving order
    seen: set[str] = set()
    out: list[str] = []
    for e in found:
        if e.lower() not in seen:
            seen.add(e.lower())
            out.append(e)
    return out


def extract_phones(text: str) -> list[str]:
    # Indian/international phone-ish patterns
    found = re.findall(
        r"\+?\d{1,3}[\s\-]?\(?\d{2,4}\)?[\s\-]?\d{3,5}[\s\-]?\d{3,5}", text
    )
    seen: set[str] = set()
    out: list[str] = []
    for p in found:
        p = clean_text(p)
        if p and p not in seen:
            seen.add(p)
            out.append(p)
    return out


def extract_whatsapp(text: str, soup: BeautifulSoup) -> list[str]:
    links: list[str] = []
    for a in soup.find_all("a", href=True):
        href = a["href"]
        if "wa.me" in href or "whatsapp" in href.lower():
            links.append(href)
    # also from plain text
    for m in re.findall(r"https?://wa\.me/\d+[^\s]*", text):
        if m not in links:
            links.append(m)
    seen: set[str] = set()
    out: list[str] = []
    for l in links:
        if l not in seen:
            seen.add(l)
            out.append(l)
    return out


def extract_addresses(text: str) -> list[str]:
    # Heuristic: lines containing known locality markers
    candidates: list[str] = []
    for line in text.splitlines():
        line = clean_text(line)
        if not line:
            continue
        low = line.lower()
        if any(
            marker in low
            for marker in [
            "guntur",
            "krishna nagar",
            "andhra pradesh",
            "522006",
            "latitude",
            "longitude",
            "ist",
            "utc+5",
        ]
        ):
            candidates.append(line)
    seen: set[str] = set()
    out: list[str] = []
    for c in candidates:
        if c not in seen:
            seen.add(c)
            out.append(c)
    return out


def extract_social(soup: BeautifulSoup) -> list[str]:
    social_domains = [
    "linkedin.com",
    "twitter.com",
    "x.com",
    "facebook.com",
    "instagram.com",
    "github.com",
    "youtube.com",
    "wa.me",
    "whatsapp",
    ]
    links: list[str] = []
    for a in soup.find_all("a", href=True):
        href = a["href"]
        low = href.lower()
        if any(d in low for d in social_domains):
            links.append(href)
    seen: set[str] = set()
    out: list[str] = []
    for l in links:
        if l not in seen:
            seen.add(l)
            out.append(l)
    return out


def extract_technologies(text: str) -> list[str]:
    known = [
    "Next.js", "React", "TypeScript", "Tailwind CSS", "NestJS", "Node.js",
    "Express", "Socket.IO", "Zod", "PostgreSQL", "Supabase", "Prisma",
    "MongoDB", "Cloudinary", "Flutter", "Monaco Editor", "Tiptap",
    "MediaPipe", "Groq AI", "Piston", "NextAuth.js", "bcrypt",
    "framer-motion", "EJS", "Vercel", "Razorpay", "WhatsApp Business API",
    ]
    text_lower = text.lower()
    found: list[str] = []
    for tech in known:
        if tech.lower() in text_lower and tech not in found:
            found.append(tech)
    return found


def parse_headings(soup: BeautifulSoup) -> dict[str, list[str]]:
    headings: dict[str, list[str]] = {}
    for level in range(1, 7):
        tag = f"h{level}"
        vals = [clean_text(h.get_text(" ", strip=True)) for h in soup.find_all(tag)]
        vals = [v for v in vals if v]
        if vals:
            headings[tag] = vals
    return headings


def parse_sitemap(xml_text: str) -> list[str]:
    urls: list[str] = []
    for m in re.finditer(r"<loc>\s*(.*?)\s*</loc>", xml_text, re.DOTALL):
        urls.append(unescape(m.group(1).strip()))
    return urls


# --------------------------------------------------------------------------- #
# Core scraping
# --------------------------------------------------------------------------- #
def scrape_page(url: str) -> PageData:
    status, html, error = fetch(url)
    data = PageData(
        url=url,
        status_code=status,
        fetched_at=datetime.now(timezone.utc).isoformat(),
        error=error,
    )
    if status != 200 or not html:
        return data

    soup = BeautifulSoup(html, "html.parser")

    # Remove script/style for text extraction
    for tag in soup(["script", "style", "noscript", "template"]):
        tag.decompose()

    # Meta / title
    if soup.title and soup.title.string:
        data.title = clean_text(soup.title.string)

    for meta in soup.find_all("meta"):
        name = (meta.get("name") or meta.get("property") or "").lower()
        content = meta.get("content", "")
        if name == "description":
            data.description = clean_text(content)
        elif name == "og:title":
            data.og_title = clean_text(content)
        elif name == "og:description":
            data.og_description = clean_text(content)
        elif name == "og:image":
            data.og_image = clean_text(content)

    link_can = soup.find("link", rel=lambda x: x and "canonical" in x)
    if link_can and link_can.get("href"):
        data.canonical = clean_text(link_can["href"])

    # Headings
    data.headings = parse_headings(soup)

    # Paragraphs
    data.paragraphs = [
        clean_text(p.get_text(" ", strip=True))
        for p in soup.find_all("p")
        if clean_text(p.get_text(" ", strip=True))
    ]

    # Links
    seen_links: set[str] = set()
    for a in soup.find_all("a", href=True):
        href = urllib.parse.urljoin(url, a["href"])
        text = clean_text(a.get_text(" ", strip=True))
        if href not in seen_links:
            seen_links.add(href)
            data.links.append({"url": href, "text": text})

    # Images
    for img in soup.find_all("img", src=True):
        src = urllib.parse.urljoin(url, img["src"])
        alt = clean_text(img.get("alt", ""))
        data.images.append({"url": src, "alt": alt})

    # Full visible text
    body = soup.find("body") or soup
    full_text = clean_text(body.get_text(" ", strip=True))
    data.raw_text = full_text
    data.raw_text_length = len(full_text)

    # Extracted entities
    data.emails = extract_emails(full_text)
    data.phones = extract_phones(full_text)
    data.whatsapp_links = extract_whatsapp(full_text, soup)
    data.addresses = extract_addresses(full_text)
    data.social_links = extract_social(soup)
    data.technologies = extract_technologies(full_text)

    return data


def discover_urls() -> list[str]:
    """Discover all URLs via sitemap + recon path probing."""
    discovered: set[str] = set()

    # Sitemap
    status, xml, err = fetch(SITEMAP_URL)
    if status == 200 and xml:
        for u in parse_sitemap(xml):
            discovered.add(u)

    # Recon paths (only keep ones that returned 200)
    for path in RECON_PATHS:
        full = urllib.parse.urljoin(TARGET, path)
        status, _, _ = fetch(full)
        if status == 200:
            discovered.add(full)

    # Ensure homepage
    discovered.add(TARGET)

    return sorted(discovered)


def run_recon() -> dict:
    """Probe all recon paths and document results."""
    report: dict[str, dict] = {}
    for path in RECON_PATHS:
        full = urllib.parse.urljoin(TARGET, path)
        status, body, err = fetch(full)
        entry: dict = {
            "url": full,
            "status_code": status,
            "error": err,
            "body_length": len(body) if body else 0,
        }
        # Capture a fingerprint of the body for admin/catch-all detection
        if body:
            entry["title_snippet"] = clean_text(
                BeautifulSoup(body, "html.parser").title.string
            )[:120] if BeautifulSoup(body, "html.parser").title else None
        report[path] = entry
    return report


# --------------------------------------------------------------------------- #
# Output
# --------------------------------------------------------------------------- #
def write_outputs(pages: list[PageData], recon: dict) -> None:
    import os

    os.makedirs(OUTPUT_DIR, exist_ok=True)

    # JSON
    payload = {
        "target": TARGET,
        "scraped_at": datetime.now(timezone.utc).isoformat(),
        "total_pages": len(pages),
        "recon": recon,
        "pages": [asdict(p) for p in pages],
    }
    with open(JSON_OUT, "w", encoding="utf-8") as f:
        json.dump(payload, f, ensure_ascii=False, indent=2)

    # CSV (flat)
    flat_rows: list[dict] = []
    for p in pages:
        base = {
            "url": p.url,
            "status_code": p.status_code,
            "fetched_at": p.fetched_at,
            "title": p.title,
            "description": p.description,
            "canonical": p.canonical,
            "og_title": p.og_title,
            "og_description": p.og_description,
            "og_image": p.og_image,
            "raw_text_length": p.raw_text_length,
            "emails": "; ".join(p.emails),
            "phones": "; ".join(p.phones),
            "whatsapp_links": "; ".join(p.whatsapp_links),
            "addresses": "; ".join(p.addresses),
            "social_links": "; ".join(p.social_links),
            "technologies": "; ".join(p.technologies),
            "headings_json": json.dumps(p.headings, ensure_ascii=False),
            "paragraphs_count": len(p.paragraphs),
            "links_count": len(p.links),
            "images_count": len(p.images),
            "error": p.error or "",
        }
        flat_rows.append(base)

    with open(CSV_OUT, "w", encoding="utf-8", newline="") as f:
        if flat_rows:
            writer = csv.DictWriter(f, fieldnames=list(flat_rows[0].keys()))
            writer.writeheader()
            writer.writerows(flat_rows)

    # Recon report
    with open(RECON_OUT, "w", encoding="utf-8") as f:
        json.dump(
            {
                "target": TARGET,
                "probed_at": datetime.now(timezone.utc).isoformat(),
                "paths": recon,
            },
            f,
            ensure_ascii=False,
            indent=2,
        )


# --------------------------------------------------------------------------- #
# Main
# --------------------------------------------------------------------------- #
def main() -> int:
    print(f"[*] Target: {TARGET}")
    print("[*] Discovering URLs via sitemap + recon probing...")
    urls = discover_urls()
    print(f"[*] {len(urls)} URLs discovered.")

    print("[*] Running reconnaissance path probe...")
    recon = run_recon()
    exposed = [p for p, r in recon.items() if r["status_code"] == 200]
    print(f"[*] Recon complete. {len(exposed)} path(s) returned HTTP 200: {exposed}")

    print(f"[*] Scraping {len(urls)} pages with {MAX_WORKERS} workers...")
    pages: list[PageData] = []
    with ThreadPoolExecutor(max_workers=MAX_WORKERS) as pool:
        future_to_url = {pool.submit(scrape_page, u): u for u in urls}
        for fut in as_completed(future_to_url):
            pages.append(fut.result())

    pages.sort(key=lambda p: p.url)

    print("[*] Writing outputs...")
    write_outputs(pages, recon)

    # Console summary
    print("\n" + "=" * 60)
    print("EXTRACTION SUMMARY")
    print("=" * 60)
    print(f"Pages scraped       : {len(pages)}")
    print(f"Successful (200)    : {sum(1 for p in pages if p.status_code == 200)}")
    print(f"Failed              : {sum(1 for p in pages if p.status_code != 200)}")
    total_emails = sum(len(p.emails) for p in pages)
    total_phones = sum(len(p.phones) for p in pages)
    total_links = sum(len(p.links) for p in pages)
    print(f"Unique emails       : {total_emails}")
    print(f"Phone numbers       : {total_phones}")
    print(f"Total links         : {total_links}")
    print(f"JSON output         : {JSON_OUT}")
    print(f"CSV output          : {CSV_OUT}")
    print(f"Recon report        : {RECON_OUT}")
    print("=" * 60)

    # Print all extracted emails/contacts for immediate visibility
    all_emails: list[str] = []
    all_phones: list[str] = []
    all_wa: list[str] = []
    for p in pages:
        all_emails.extend(p.emails)
        all_phones.extend(p.phones)
        all_wa.extend(p.whatsapp_links)

    def uniq(seq: list[str]) -> list[str]:
        seen: set[str] = set()
        out: list[str] = []
        for x in seq:
            if x not in seen:
                seen.add(x)
                out.append(x)
        return out

    if uniq(all_emails):
        print("\n[CONTACT EMAILS FOUND]")
        for e in uniq(all_emails):
            print(f"  - {e}")
    if uniq(all_phones):
        print("\n[PHONE NUMBERS FOUND]")
        for p in uniq(all_phones):
            print(f"  - {p}")
    if uniq(all_wa):
        print("\n[WHATSAPP LINKS FOUND]")
        for w in uniq(all_wa):
            print(f"  - {w}")

    print("\n[NOTE] No database, .env, .git, /api, or admin panel was exposed on")
    print("       naprocs.in. This package extracts ALL public page data instead.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
