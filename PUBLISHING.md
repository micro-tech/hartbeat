# Publishing Hartbeat to crates.io

This guide walks you through the process of publishing the `hartbeat` crate to crates.io.

## Pre-Publishing Checklist

Before publishing, ensure all of these items are complete:

### ✅ Documentation
- [x] README.md is complete and comprehensive
- [x] All public API items have doc comments
- [x] Examples are provided and working
- [x] CHANGELOG.md is up to date
- [x] LICENSE file exists (MIT)

### ✅ Code Quality
- [x] All tests pass (`cargo test`)
- [x] No clippy warnings (`cargo clippy --all-targets --all-features -- -D warnings`)
- [x] Code is formatted (`cargo fmt`)
- [x] No compilation errors (`cargo check`)

### ✅ Package Metadata
- [x] `Cargo.toml` has all required fields:
  - `name`
  - `version`
  - `authors`
  - `edition`
  - `description`
  - `license`
  - `readme`
  - `homepage`
  - `repository`
  - `keywords`
  - `categories`

### ✅ Version Control
- [ ] All changes are committed to git
- [ ] Working directory is clean
- [ ] Version tag is created (e.g., `v0.1.0`)

## Step-by-Step Publishing Guide

### 1. Login to crates.io

First, you need to authenticate with crates.io:

```bash
cargo login
```

You'll be prompted to enter your API token. Get your token from:
https://crates.io/settings/tokens

### 2. Verify Package Contents

Check what files will be included in the package:

```bash
cargo package --list
```

Review the list to ensure all necessary files are included and no sensitive files are present.

### 3. Build the Package

Create a `.crate` file to verify everything builds correctly:

```bash
cargo package
```

This will create a package in `target/package/hartbeat-0.1.0.crate`.

### 4. Test the Package

Install the packaged version locally to ensure it works:

```bash
cargo install --path .
```

Or test the built package:

```bash
cd target/package/hartbeat-0.1.0
cargo test
```

### 5. Publish to crates.io

If everything looks good, publish the crate:

```bash
cargo publish
```

**Note**: Publishing is permanent! You cannot delete or modify a published version.

### 6. Verify Publication

After publishing, verify your crate appears on crates.io:

- Visit: https://crates.io/crates/hartbeat
- Check documentation: https://docs.rs/hartbeat

### 7. Tag the Release

Create a git tag for the release:

```bash
git tag -a v0.1.0 -m "Release version 0.1.0"
git push origin v0.1.0
```

### 8. Create GitHub Release

1. Go to your repository on GitHub
2. Click "Releases" → "Create a new release"
3. Select the tag you just created
4. Title: "v0.1.0 - Initial Release"
5. Description: Copy relevant sections from CHANGELOG.md
6. Publish release

## Common Issues and Solutions

### Issue: "no authentication token found"

**Solution**: Run `cargo login` with your crates.io API token.

### Issue: "crate name is already taken"

**Solution**: Choose a different name in `Cargo.toml` and update all documentation.

### Issue: "failed to verify package tarball"

**Solution**: Ensure all files referenced in `Cargo.toml` exist and are committed to git.

### Issue: "description too short"

**Solution**: Ensure the `description` field in `Cargo.toml` is at least 3 characters.

### Issue: "license file not found"

**Solution**: Ensure `LICENSE` file exists in the repository root.

## Publishing Updates

When publishing a new version:

1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md` with changes
3. Commit all changes
4. Tag the release
5. Run `cargo publish`
6. Push tags to GitHub
7. Create GitHub release

### Version Numbering

Follow Semantic Versioning (SemVer):

- **Patch** (0.1.X): Bug fixes, no breaking changes
- **Minor** (0.X.0): New features, no breaking changes
- **Major** (X.0.0): Breaking changes

For pre-1.0 versions, breaking changes are allowed in minor versions.

## Post-Publishing Checklist

- [ ] Verify crate appears on crates.io
- [ ] Check documentation builds on docs.rs
- [ ] Test installing from crates.io: `cargo install hartbeat`
- [ ] Update repository README badges (if needed)
- [ ] Announce on relevant platforms (Reddit, Discord, etc.)
- [ ] Monitor for initial bug reports or issues

## Yanking a Version (Emergency Only)

If a critical bug is discovered immediately after publishing:

```bash
cargo yank --vers 0.1.0
```

This prevents new projects from using the version, but doesn't delete it.

To un-yank:

```bash
cargo yank --vers 0.1.0 --undo
```

## Resources

- [The Cargo Book - Publishing](https://doc.rust-lang.org/cargo/reference/publishing.html)
- [crates.io Policies](https://crates.io/policies)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [Semantic Versioning](https://semver.org/)

## Support

If you encounter issues:

1. Check the [Cargo Book](https://doc.rust-lang.org/cargo/)
2. Search [Rust Users Forum](https://users.rust-lang.org/)
3. Ask in [Rust Discord](https://discord.gg/rust-lang)
4. Open an issue on GitHub

---

**Remember**: Once published, a version cannot be changed or deleted. Always double-check before running `cargo publish`!