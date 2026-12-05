#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Offline deterministic English & Tech/Office lexicon enricher for Dboard.

Harvests high-frequency real-world English words from open-license Leipzig
Corpora (Wikipedia EN + News EN) and merges curated modern Tech/Linux/AI/Office
terms, then filters EVERY candidate through Dboard's own Rust Telex collision
detector (`cargo run -q -p dboard-engine --example filter_lexicon`) before
updating `engine/src/english_extended.txt`.

Guarantees:
- Strictly sorted, deduplicated lowercase ASCII (`len 4..=28`)
- Zero collisions with `vietnamese.cm.dict` (direct or via Telex composition)
- Zero duplicates with `engine/src/english_words.txt`
- 100% offline-reproducible once corpora are cached in `--cache-dir`
"""

from __future__ import annotations

import argparse
import collections
import pathlib
import re
import subprocess
import tarfile
import urllib.request

EN_CORPORA = [
    (
        "eng_wikipedia_2016_30K.tar.gz",
        "https://downloads.wortschatz-leipzig.de/corpora/eng_wikipedia_2016_30K.tar.gz",
    ),
    (
        "eng_news_2020_30K.tar.gz",
        "https://downloads.wortschatz-leipzig.de/corpora/eng_news_2020_30K.tar.gz",
    ),
]

ASCII_WORD_RE = re.compile(r"\b[a-z]{4,28}\b")

# Modern Tech / Linux / Wayland / Cloud / DevOps / AI / Office terms often
# absent from older 2016-2020 general English dictionaries.
MODERN_TECH_OFFICE_SEEDS: list[str] = [
    # Linux / Wayland / Desktop
    "hyprland", "wayland", "wlroots", "swaybg", "waybar", "mako", "wofi", "rofi",
    "alacritty", "ghostty", "wezterm", "kitty", "neovim", "helix", "zellij",
    "tmux", "ripgrep", "starship", "systemd", "journalctl", "flatpak", "appimage",
    "snapcraft", "evdev", "uinput", "xwayland", "xkbcommon", "libinput", "pipewire",
    "wireplumber", "polkit", "pinentry", "keepassxc", "bitwarden", "udevadm",
    "systemctl", "chmod", "chown", "dotfiles", "symlink", "symlinks", "chroot",
    "apparmor", "selinux", "seccomp", "cgroups", "namespaces", "initramfs",
    "bootloader", "grub", "btrfs", "ext4", "zfs", "nvme", "distro", "distros",
    "fedora", "ubuntu", "debian", "archlinux", "nixos", "cachyos", "endeavouros",
    "popos", "cosmic", "gnome", "kde", "plasma", "xfce", "sway",
    # Networking / Cloud / DevOps
    "tailscale", "wireguard", "cloudflare", "vercel", "netlify", "supabase",
    "firebase", "mongodb", "postgresql", "postgres", "sqlite", "redis", "valkey",
    "kafka", "rabbitmq", "nats", "nginx", "caddy", "traefik", "haproxy", "envoy",
    "docker", "podman", "containerd", "kubernetes", "kubectl", "helm", "kustomize",
    "minikube", "terraform", "opentofu", "ansible", "vagrant", "packer", "pulumi",
    "prometheus", "grafana", "loki", "datadog", "sentry", "opentelemetry", "jaeger",
    "github", "gitlab", "bitbucket", "jenkins", "circleci", "argocd", "fluxcd",
    "istio", "cilium", "ebpf", "bpftrace", "strace", "ltrace", "valgrind",
    "flamegraph", "autoscaling", "loadbalancer", "sidecar", "configmap",
    "statefulset", "daemonset", "ingress", "egress", "subnet", "failover",
    "downtime", "uptime", "webhook", "webhooks", "websocket", "websockets",
    "microservice", "microservices", "serverless", "monorepo", "polyrepo",
    # Programming / Rust / JS / Python
    "rustup", "clippy", "rustfmt", "tokio", "serde", "axum", "actix", "tonic",
    "reqwest", "clap", "anyhow", "thiserror", "tracing", "wasm", "webgl", "webgpu",
    "typescript", "javascript", "nodejs", "deno", "pnpm", "yarn", "webpack",
    "vite", "esbuild", "turbopack", "eslint", "prettier", "biome", "nextjs",
    "nuxtjs", "svelte", "sveltekit", "astro", "remix", "tailwind", "tailwindcss",
    "graphql", "grpc", "protobuf", "openapi", "swagger", "oauth", "oidc", "saml",
    "codebase", "refactor", "refactored", "refactoring", "hotfix", "hotfixes",
    "rollback", "rollbacks", "backport", "backported", "changelog", "changelogs",
    "lockfile", "lockfiles", "boilerplate", "middleware", "entrypoint", "endpoint",
    "endpoints", "payload", "payloads", "serializer", "deserializer", "async",
    "await", "mutex", "rwlock", "deadlock", "deadlocks", "livelock", "race",
    "benchmark", "benchmarks", "benchmarking", "throughput", "latency", "latencies",
    "profiler", "profiling", "linter", "linters", "linting", "formatter",
    "transpiler", "bundler", "minifier", "polyfill", "sourcemaps",
    "fastapi", "pydantic", "uvicorn", "gunicorn", "pytest", "mypy", "ruff",
    "poetry", "conda", "virtualenv", "pipenv", "numpy", "pandas", "scipy",
    "jupyter", "matplotlib", "scikit", "sqlalchemy", "alembic", "celery",
    # AI / LLM / ML
    "ollama", "llama", "openai", "chatgpt", "claude", "gemini", "anthropic",
    "deepseek", "mistral", "huggingface", "pytorch", "tensorflow", "onnx",
    "tokenizer", "tokenizers", "tokenization", "embeddings", "embedding",
    "finetune", "finetuning", "quantized", "quantization", "inference", "prompting",
    "agentic", "copilot", "cursor", "antigravity", "vllm", "llamacpp",
    # Security / Testing / QA
    "dependabot", "renovate", "sonarqube", "codecov", "playwright", "cypress",
    "selenium", "puppeteer", "storybook", "fuzzing", "fuzzer", "sanitizers",
    "sigstore", "cosign", "trivy", "grype", "syft", "sbom", "pentest", "pentesting",
    "phishing", "ransomware", "malware", "keylogger", "sandboxing", "sandboxed",
    # Modern Office / SaaS / Productivity
    "figma", "notion", "confluence", "jira", "linear", "slack", "discord",
    "telegram", "whatsapp", "zalo", "messenger", "gmail", "outlook", "excel",
    "powerpoint", "onenote", "sharepoint", "trello", "asana", "clickup",
    "airtable", "miro", "loom", "calendly", "zoom", "webex", "teams", "skype",
    "spotify", "youtube", "netflix", "twitch", "reddit", "linkedin", "facebook",
    "instagram", "tiktok", "threads", "bluesky", "mastodon", "shopify", "stripe",
    "paypal", "momo", "vnpay", "zalopay", "markdown", "spreadsheet", "spreadsheets",
    "slideshow", "webinar", "webinars", "onboarding", "offboarding", "standup",
    "standups", "retrospective", "deliverable", "deliverables", "roadmap",
    "roadmaps", "milestone", "milestones", "stakeholder", "stakeholders",
    "workflow", "workflows", "timesheet", "timesheets", "invoicing", "payroll",
    "ecommerce", "fintech", "edtech", "saas", "paas", "iaas", "devops", "devsecops",
    "mlops", "gitops", "sysadmin", "frontend", "backend", "fullstack",
]


def ensure_corpus(cache_dir: pathlib.Path, filename: str, url: str) -> pathlib.Path:
    cache_dir.mkdir(parents=True, exist_ok=True)
    dest = cache_dir / filename
    if not dest.exists():
        print(f"[enrich_lexicon] Downloading {url} ...")
        urllib.request.urlretrieve(url, dest)
    return dest


def harvest_leipzig_english_words(
    cache_dir: pathlib.Path, min_freq: int
) -> set[str]:
    counts: collections.Counter[str] = collections.Counter()
    for filename, url in EN_CORPORA:
        tar_path = ensure_corpus(cache_dir, filename, url)
        with tarfile.open(tar_path, "r:gz") as tf:
            for member in tf.getmembers():
                if not member.name.endswith("-sentences.txt"):
                    continue
                f = tf.extractfile(member)
                if f is None:
                    continue
                for raw_line in f:
                    line = raw_line.decode("utf-8", errors="ignore")
                    parts = line.split("\t", 1)
                    text = parts[1] if len(parts) == 2 else line
                    # Only harvest strictly lowercase words in context so we
                    # avoid proper-noun clutter (foreign place/person names).
                    for tok in ASCII_WORD_RE.findall(text):
                        counts[tok] += 1
    harvested = {w for w, c in counts.items() if c >= min_freq}
    # Morphological closure: whenever an inflected form (`renamed`, `mirrors`,
    # `running`) meets `min_freq`, also include its base lemma if observed in
    # the corpus (`freq >= 1`) so SymSpell never "corrects" a base verb/noun
    # into its past/plural inflection (`rename` -> `renamed`).
    base_additions: set[str] = set()
    for w in harvested:
        for suffix in ("d", "s", "ed", "es", "er", "ly", "ing"):
            if w.endswith(suffix) and len(w) - len(suffix) >= 4:
                stem = w[: -len(suffix)]
                if counts.get(stem, 0) >= 1:
                    base_additions.add(stem)
                if suffix in ("ed", "er", "ing") and counts.get(stem + "e", 0) >= 1:
                    base_additions.add(stem + "e")
    harvested |= base_additions
    print(
        f"[enrich_lexicon] Harvested {len(harvested):,} lowercase English words "
        f"(freq >= {min_freq}, +{len(base_additions):,} base lemmas) from Leipzig corpora"
    )
    return harvested


def filter_with_rust_engine(repo_root: pathlib.Path, candidates: set[str]) -> list[str]:
    payload = "\n".join(sorted(candidates)) + "\n"
    proc = subprocess.run(
        ["cargo", "run", "-q", "-p", "dboard-engine", "--example", "filter_lexicon"],
        cwd=repo_root,
        input=payload,
        text=True,
        capture_output=True,
        check=True,
    )
    return sorted({line.strip() for line in proc.stdout.splitlines() if line.strip()})


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Enrich engine/src/english_extended.txt with collision-free words."
    )
    parser.add_argument(
        "--cache-dir",
        type=pathlib.Path,
        default=pathlib.Path("/tmp/dboard-lm-corpora"),
        help="Directory to cache downloaded Leipzig corpora.",
    )
    parser.add_argument(
        "--min-freq",
        type=int,
        default=5,
        help="Minimum frequency in Leipzig EN corpora for harvested words.",
    )
    parser.add_argument(
        "--offline-only",
        action="store_true",
        help="Only merge curated MODERN_TECH_OFFICE_SEEDS without downloading corpora.",
    )
    args = parser.parse_args()

    repo_root = pathlib.Path(__file__).resolve().parent.parent
    core_path = repo_root / "engine" / "src" / "english_words.txt"
    ext_path = repo_root / "engine" / "src" / "english_extended.txt"

    core_words = {
        line.strip().lower()
        for line in core_path.read_text(encoding="utf-8").splitlines()
        if line.strip() and not line.strip().startswith("#")
    }
    existing_ext = {
        line.strip().lower()
        for line in ext_path.read_text(encoding="utf-8").splitlines()
        if line.strip() and not line.strip().startswith("#")
    }

    candidates = set(existing_ext)
    candidates.update(w.lower() for w in MODERN_TECH_OFFICE_SEEDS)
    if not args.offline_only:
        candidates.update(harvest_leipzig_english_words(args.cache_dir, args.min_freq))

    # Remove anything already in Tier-1 `english_words.txt` (avoid duplication).
    candidates -= core_words

    filtered = filter_with_rust_engine(repo_root, candidates)
    added = len(set(filtered) - existing_ext)
    removed = len(existing_ext - set(filtered))

    ext_path.write_text("\n".join(filtered) + "\n", encoding="utf-8")
    print(
        f"[enrich_lexicon] Updated {ext_path}: {len(existing_ext):,} -> {len(filtered):,} words "
        f"(+{added:,} added, -{removed:,} removed, 100% Telex collision-free)"
    )


if __name__ == "__main__":
    main()
