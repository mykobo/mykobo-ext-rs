# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

mykobo-ext-rs is a Rust library providing blockchain compliance integrations for the MyKobo platform:
- **IP Geolocation** via Free IP API - identify geographic location of requests
- **Address Risk Screening** via Merkel Science API - detect risky blockchain addresses

## Build Commands

```bash
# Run tests (uses cargo-nextest)
make test

# Format, lint, check, and test
make prepare

# Semantic versioning release
make release
```

Manual commands:
```bash
cargo build                    # Build library
cargo nextest run              # Run tests (preferred)
cargo test                     # Run tests (standard)
cargo fmt --all                # Format code
cargo clippy                   # Lint
```

Run a single test:
```bash
cargo nextest run test_name
cargo test test_name
```

## Architecture

### Module Structure

**src/lib.rs** - Root module with custom `Error` type that converts from serde_json, io, and reqwest errors.

**src/geolocation/** - IP geolocation client
- `GeoLocatorClient` implements `Geolocator` trait
- Configured via `GeoLocatorConfig` (host + path)
- Async HTTP GET, returns `FreeIpApiResponse`

**src/monitoring/** - Blockchain address screening
- `MerkelScienceMonitoring` implements `Monitoring` trait
- Requires env vars: `MERKEL_SCIENCE_HOST`, `MERKEL_SCIENCE_API_KEY`
- Maps platform names to blockchain IDs via `anchor_to_chain()`:
  - "PLATFORM" | "STELLAR" | "MYKOBO" → 13
  - "SOLANA" → 24
- Returns `AddressScreeningResponse` with risk_level (0-5 scale)

### Design Patterns

- Trait-based abstraction for testability
- Async/await with tokio runtime
- Error propagation using custom Error type with From implementations
- HTTP mocking in tests via httpmock

### Tests

Tests mirror src/ structure in `tests/` directory with:
- Integration tests using httpmock for API mocking
- Deserialization tests with JSON fixtures in `tests/geolocation/fixtures/`
