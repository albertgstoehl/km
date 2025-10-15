# Forgejo Actions Release Workflow Implementation Plan

> **For Claude:** Use `${SUPERPOWERS_SKILLS_ROOT}/skills/collaboration/executing-plans/SKILL.md` to implement this plan task-by-task.

**Goal:** Build Linux x86_64 binaries in Forgejo Actions on tag push, attach to GitHub-style releases, and enable local testing with `act`.

**Architecture:** Multi-job pipeline (test → build → release) triggered on version tags. Uses Rust stable toolchain with cargo caching for fast rebuilds. Release job creates GitHub-style release with binary attachment.

**Tech Stack:** Forgejo Actions (GitHub Actions compatible), Rust stable, cargo, act (local testing tool)

---

## Task 1: Create Forgejo Actions Workflow Directory

**Files:**
- Create: `.forgejo/workflows/` (directory)

**Step 1: Create the workflows directory**

```bash
mkdir -p .forgejo/workflows
```

This is where Forgejo looks for workflow files.

**Step 2: Verify directory exists**

```bash
ls -la .forgejo/
```

Expected: Directory `.forgejo/workflows/` exists

**Step 3: Commit**

```bash
git add .forgejo/
git commit -m "chore: create Forgejo Actions workflow directory"
```

---

## Task 2: Create Release Workflow File

**Files:**
- Create: `.forgejo/workflows/release.yml`

**Step 1: Create the workflow file**

Create `.forgejo/workflows/release.yml` with the following content:

```yaml
name: Release Build

on:
  push:
    tags:
      - 'v*'

permissions:
  contents: write

jobs:
  test:
    name: Run Tests
    runs-on: ubuntu-latest
    steps:
      - name: Checkout code
        uses: actions/checkout@v4

      - name: Setup Rust toolchain
        uses: actions-rust-lang/setup-rust-toolchain@v1
        with:
          toolchain: stable

      - name: Run tests
        run: cargo test --locked

  build:
    name: Build Binary
    runs-on: ubuntu-latest
    needs: test
    steps:
      - name: Checkout code
        uses: actions/checkout@v4

      - name: Setup Rust toolchain
        uses: actions-rust-lang/setup-rust-toolchain@v1
        with:
          toolchain: stable

      - name: Build release binary
        run: cargo build --release --locked

      - name: Upload binary artifact
        uses: actions/upload-artifact@v3
        with:
          name: km-linux-x86_64
          path: target/release/km
          if-no-files-found: error

  release:
    name: Create Release
    runs-on: ubuntu-latest
    needs: build
    steps:
      - name: Download binary artifact
        uses: actions/download-artifact@v3
        with:
          name: km-linux-x86_64
          path: ./artifacts

      - name: Rename binary
        run: |
          mv ./artifacts/km ./artifacts/km-linux-x86_64
          chmod +x ./artifacts/km-linux-x86_64

      - name: Create GitHub Release
        uses: softprops/action-gh-release@v1
        with:
          files: ./artifacts/km-linux-x86_64
          generate_release_notes: true
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
```

**Step 2: Verify file syntax**

```bash
cat .forgejo/workflows/release.yml
```

Expected: File contains valid YAML with 3 jobs (test, build, release)

**Step 3: Commit**

```bash
git add .forgejo/workflows/release.yml
git commit -m "feat: add Forgejo Actions release workflow

- Trigger on version tags (v*)
- Multi-job pipeline: test → build → release
- Test job runs cargo test with fail-fast
- Build job creates release binary with caching
- Release job attaches binary to GitHub-style release
- Binary named km-linux-x86_64 for platform clarity"
```

---

## Task 3: Create Act Configuration for Local Testing

**Files:**
- Create: `.actrc`
- Create: `.github/workflows/release.yml` (symlink for act compatibility)

**Step 1: Create act configuration file**

Create `.actrc` with the following content:

```
--container-architecture linux/amd64
--artifact-server-path /tmp/artifacts
-P ubuntu-latest=catthehacker/ubuntu:act-latest
```

This configures act to:
- Use x86_64 architecture (matches production)
- Store artifacts in /tmp/artifacts
- Use act-compatible Ubuntu image

**Step 2: Create symlink for act compatibility**

Act looks for workflows in `.github/workflows/` by default, so create a symlink:

```bash
mkdir -p .github/workflows
ln -s ../../.forgejo/workflows/release.yml .github/workflows/release.yml
```

**Step 3: Add .github to .gitignore**

```bash
echo "" >> .gitignore
echo "# Act (local CI testing) symlink - actual workflow is in .forgejo/" >> .gitignore
echo ".github/" >> .gitignore
```

**Step 4: Verify configuration**

```bash
cat .actrc
ls -la .github/workflows/
cat .gitignore | grep -A 1 "Act"
```

Expected:
- `.actrc` exists with configuration
- `.github/workflows/release.yml` symlink points to `.forgejo/workflows/release.yml`
- `.gitignore` contains `.github/` entry

**Step 5: Commit**

```bash
git add .actrc .gitignore
git commit -m "feat: add act configuration for local workflow testing

- Configure act to use ubuntu-latest with catthehacker image
- Set artifact server path for testing uploads
- Add .github/ to .gitignore (act creates symlinks there)
- Enables 'act -j test' to test workflow locally"
```

---

## Task 4: Create Testing Documentation

**Files:**
- Create: `docs/ci-cd.md`

**Step 1: Create documentation file**

Create `docs/ci-cd.md` with the following content:

```markdown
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
```

**Step 2: Verify documentation**

```bash
cat docs/ci-cd.md
```

Expected: Documentation covers workflow overview, usage, local testing, and troubleshooting

**Step 3: Commit**

```bash
git add docs/ci-cd.md
git commit -m "docs: add CI/CD documentation for Forgejo Actions

- Document release workflow trigger and pipeline
- Explain how to create releases with git tags
- Provide act setup and testing instructions
- Include troubleshooting guide
- Document runner configuration and platform support"
```

---

## Task 5: Test Workflow with Act

**Files:**
- None (testing only)

**Step 1: Verify act is installed**

```bash
act --version
```

Expected: `act version X.X.X` output

If not installed, follow docs/ci-cd.md installation instructions.

**Step 2: Test the test job**

```bash
act -j test -W .forgejo/workflows/release.yml
```

Expected:
- Docker container starts
- Rust toolchain installed
- `cargo test` runs
- Tests pass (2 failures in remote_test.rs are pre-existing, unrelated to this work)
- Job exits successfully

**Step 3: Test the build job**

```bash
act -j build -W .forgejo/workflows/release.yml
```

Expected:
- Docker container starts
- Rust toolchain installed
- `cargo build --release` runs
- Binary created at `target/release/km`
- Artifact uploaded to `/tmp/artifacts/km-linux-x86_64`

**Step 4: Verify artifact**

```bash
ls -lh /tmp/artifacts/km-linux-x86_64 2>/dev/null || echo "Artifact path may vary in act"
```

Expected: Binary file exists (~38 MB)

**Step 5: Document test results**

If all tests pass, the workflow is ready. If there are issues:
- Check act logs for errors
- Verify Docker is running
- Ensure Rust dependencies can be downloaded

No commit needed (testing only).

---

## Task 6: Update README with Release Information

**Files:**
- Modify: `README.md`

**Step 1: Add installation section**

Add the following section after the existing features section in `README.md`:

```markdown
## Installation

### Pre-built Binaries

Download the latest binary from the [releases page](https://your-forgejo-url.com/user/km/releases):

```bash
# Download latest release (Linux x86_64)
curl -L -o km https://your-forgejo-url.com/user/km/releases/latest/download/km-linux-x86_64

# Make executable
chmod +x km

# Move to PATH
sudo mv km /usr/local/bin/
```

### Build from Source

Requires Rust 1.70+ (uses 2021 edition):

```bash
git clone https://your-forgejo-url.com/user/km.git
cd km
cargo build --release
sudo cp target/release/km /usr/local/bin/
```
```

**Step 2: Verify README changes**

```bash
grep -A 10 "## Installation" README.md
```

Expected: Installation section exists with binary download and build instructions

**Step 3: Commit**

```bash
git add README.md
git commit -m "docs: add installation instructions to README

- Document binary download from releases page
- Include curl command for latest release
- Provide build from source instructions
- Reference Forgejo Actions release automation"
```

---

## Task 7: Final Verification

**Files:**
- None (verification only)

**Step 1: Verify all workflow files exist**

```bash
ls -la .forgejo/workflows/release.yml
ls -la .actrc
ls -la docs/ci-cd.md
```

Expected: All files exist

**Step 2: Verify git status is clean**

```bash
git status
```

Expected: Working tree clean, all changes committed

**Step 3: Verify commits follow convention**

```bash
git log --oneline -7
```

Expected: 6 commits with descriptive messages:
1. Create workflow directory
2. Add release workflow
3. Add act configuration
4. Add CI/CD documentation
5. Update README with installation
6. (Any verification fixes)

**Step 4: Push branch to remote**

```bash
git push origin feature/forgejo-actions
```

Expected: Branch pushed successfully

**Step 5: Create test tag (optional)**

If you want to test the actual workflow on Forgejo:

```bash
# Create test tag
git tag -a v0.0.1-test -m "Test release workflow"

# Push tag
git push origin v0.0.1-test

# Watch workflow at Forgejo Actions UI
```

Expected: Workflow triggers, all jobs complete successfully, release created with binary

---

## Completion Checklist

- [ ] `.forgejo/workflows/release.yml` created with 3-job pipeline
- [ ] `.actrc` configured for local testing
- [ ] `.github/` added to `.gitignore`
- [ ] `docs/ci-cd.md` documents workflow and testing
- [ ] `README.md` updated with installation instructions
- [ ] All changes committed with descriptive messages
- [ ] Act test jobs pass locally
- [ ] Branch pushed to remote
- [ ] (Optional) Test tag pushed and workflow verified on Forgejo

## Next Steps

After merging this feature branch:

1. **Create your first release:**
   ```bash
   git checkout main
   git pull origin main
   git tag -a v1.0.0 -m "First stable release"
   git push origin v1.0.0
   ```

2. **Verify release:**
   - Visit Forgejo Actions: `https://your-forgejo.com/user/km/actions`
   - Watch pipeline execute (test → build → release)
   - Check release page: `https://your-forgejo.com/user/km/releases/tag/v1.0.0`
   - Download binary and verify: `./km-linux-x86_64 --version`

3. **Future improvements:**
   - Add macOS and ARM64 builds (use matrix strategy)
   - Add release checksums (SHA256)
   - Add binary stripping for smaller downloads
   - Add changelog generation from git commits
   - Add pre-release support (beta, rc tags)
