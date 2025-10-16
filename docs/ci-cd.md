# CI/CD: Forgejo Actions

## Overview

This project uses Forgejo Actions to automatically build and release binaries when version tags are pushed.

## Workflow Trigger

The release workflow (`.forgejo/workflows/release.yml`) triggers on:
- Tag pushes matching `v*` pattern (e.g., `v1.0.0`, `v2.1.3`)

## Pipeline Jobs

### 1. Test Job
- Runs: `cargo test --locked`
- Purpose: Fail fast if tests break
- Duration: ~30 seconds (with cache)

### 2. Build Job
- Depends on: Test job passing
- Runs: `cargo build --release --locked`
- Produces: `km` binary (~38 MB)
- Caching: Cargo registry and target directory
- Duration: ~1-2 minutes (with cache), ~5-8 minutes (cold)

### 3. Release Job
- Depends on: Build job passing
- Downloads binary artifact
- Renames to `km-linux-x86_64`
- Creates GitHub-style release at tag
- Attaches binary to release
- Auto-generates release notes from commits

## Creating a Release

```bash
# Tag the release
git tag -a v1.0.0 -m "Release version 1.0.0"

# Push the tag
git push origin v1.0.0

# Watch the workflow at:
# https://your-forgejo.com/user/km/actions
```

## Local Testing with Act

[Act](https://github.com/nektos/act) lets you test Forgejo Actions locally.

### Install Act

```bash
# macOS
brew install act

# Linux
curl https://raw.githubusercontent.com/nektos/act/master/install.sh | sudo bash
```

### Test Individual Jobs

```bash
# Test the test job
act -j test

# Test the build job (requires test to pass)
act -j build

# Test the release job (dry run, won't actually create release)
act -j release
```

### Test Full Workflow

```bash
# Simulate a tag push
act push -e <(echo '{"ref": "refs/tags/v1.0.0"}')
```

### Act Configuration

The `.actrc` file configures act to:
- Use x86_64 architecture (matches production runner)
- Store artifacts in `/tmp/artifacts` (inspect after run)
- Use `catthehacker/ubuntu:act-latest` image (smaller, faster)

## Troubleshooting

### Tests Fail in CI but Pass Locally

Ensure you're running the same Rust version:
```bash
rustup default stable
cargo test --locked
```

### Build Fails with Cache Issues

Cargo cache can become stale. The workflow automatically handles this, but locally:
```bash
cargo clean
cargo build --release
```

### Act Fails with "permission denied"

Act requires Docker. Ensure Docker is running:
```bash
docker ps
```

### Binary Not Attached to Release

Check:
1. Workflow completed successfully
2. `GITHUB_TOKEN` secret has `contents: write` permission (Forgejo auto-provides this)
3. Release created at: `https://your-forgejo.com/user/km/releases/tag/v1.0.0`

## Platform Support

Currently building:
- **Linux x86_64** (Ubuntu latest runner)

To add more platforms in the future, convert the `build` job to use a matrix strategy:

```yaml
build:
  strategy:
    matrix:
      include:
        - os: ubuntu-latest
          target: x86_64-unknown-linux-gnu
          name: km-linux-x86_64
        - os: macos-latest
          target: x86_64-apple-darwin
          name: km-macos-x86_64
```

## Runner Information

Workflow runs on:
- Runner: `hetzner-01` (self-hosted)
- Labels: `ubuntu-latest`, `ubuntu-latest-fml128`, `ubuntu-latest-shared`
- Rust: stable channel (latest stable version)
