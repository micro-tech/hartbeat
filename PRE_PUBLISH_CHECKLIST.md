# 🚀 Pre-Publication Checklist for Hartbeat v0.1.0

Complete this checklist before running `cargo publish` to ensure a successful publication to crates.io.

**Date:** _________________  
**Reviewer:** _________________

---

## 📋 Critical Pre-Flight Checks

### Documentation Review

- [ ] **README.md** is complete and renders correctly
  - [ ] All badges are properly formatted
  - [ ] Code examples are accurate
  - [ ] Links are valid (GitHub repo exists)
  - [ ] Author information is correct
  
- [ ] **LICENSE** file exists and is correct
  - [ ] MIT License text is present
  - [ ] Copyright year is 2026
  - [ ] Author name is "John McConnell"

- [ ] **CHANGELOG.md** is up to date
  - [ ] Version 0.1.0 is documented
  - [ ] All features are listed
  - [ ] Date is correct

- [ ] **QUICKSTART.md** examples work
  - [ ] Installation instructions are accurate
  - [ ] Code examples compile and run

### Code Quality

- [ ] **All tests pass**
  ```bash
  cargo test
  ```
  Expected: 1 passed; 0 failed

- [ ] **No clippy warnings**
  ```bash
  cargo clippy --all-targets --all-features -- -D warnings
  ```
  Expected: Finished with no warnings

- [ ] **Code is formatted**
  ```bash
  cargo fmt --check
  ```
  Expected: No changes needed

- [ ] **Clean build**
  ```bash
  cargo clean && cargo build --release
  ```
  Expected: Successful compilation

- [ ] **Examples run correctly**
  ```bash
  cargo run --example demo
  ```
  Expected: Runs without errors

### Package Metadata (Cargo.toml)

- [ ] **name** = "hartbeat" (verify name is available on crates.io)
- [ ] **version** = "0.1.0"
- [ ] **edition** = "2021" (not 2024)
- [ ] **authors** includes "John McConnell <john.microtech@gmail.com>"
- [ ] **license** = "MIT"
- [ ] **description** is present and descriptive (>= 3 chars)
- [ ] **readme** = "README.md"
- [ ] **homepage** URL is valid
- [ ] **repository** URL is valid (https://github.com/micro-tech/hartbeat)
- [ ] **keywords** array has 5 or fewer items
- [ ] **categories** are valid crates.io categories

### Required Files

- [ ] `README.md` exists
- [ ] `LICENSE` exists
- [ ] `Cargo.toml` is complete
- [ ] `src/lib.rs` exists and has public API
- [ ] `heartbeat.md` example file exists
- [ ] `config.toml` example exists
- [ ] `.gitignore` is configured

### Version Control

- [ ] **All changes are committed**
  ```bash
  git status
  ```
  Expected: "working tree clean"

- [ ] **On correct branch** (usually `main` or `master`)
  ```bash
  git branch --show-current
  ```

- [ ] **Remote repository exists**
  ```bash
  git remote -v
  ```
  Expected: GitHub URL matches Cargo.toml repository field

- [ ] **Version tag is ready** (don't push yet)
  ```bash
  git tag -a v0.1.0 -m "Release version 0.1.0"
  ```

### Package Verification

- [ ] **Package builds correctly**
  ```bash
  cargo package --allow-dirty --list
  ```
  Review the file list - ensure no sensitive files

- [ ] **Package size is reasonable**
  ```bash
  cargo package --allow-dirty
  ```
  Check: "Packaged X files, Y KiB"
  Expected: < 100 KiB

- [ ] **Verification succeeds**
  Look for: "Verifying hartbeat v0.1.0"
  Expected: Compilation succeeds

### Repository Checks

- [ ] **GitHub repository is public**
  - Visit: https://github.com/micro-tech/hartbeat
  - Verify it's accessible without login

- [ ] **Repository has description**
  - Should match Cargo.toml description

- [ ] **Repository has topics/tags**
  - Suggested: rust, heartbeat, monitoring, llm, ai-agent

### Crates.io Preparation

- [ ] **Crates.io account exists**
  - Visit: https://crates.io/
  - Verify you're logged in

- [ ] **API token is ready**
  - Get from: https://crates.io/settings/tokens
  - Token should have "publish-new" permission

- [ ] **Crate name is available**
  - Search: https://crates.io/crates/hartbeat
  - Expected: "No results" (if first publication)

- [ ] **Authenticated with cargo**
  ```bash
  cargo login [YOUR_TOKEN]
  ```
  Expected: "Login token saved"

### Final Verification

- [ ] **Review all public API docs**
  ```bash
  cargo doc --open
  ```
  Check that all public items are documented

- [ ] **Test installation from local package**
  ```bash
  cargo install --path .
  ```
  Expected: Successful installation

- [ ] **Run installed binary**
  ```bash
  hartbeat
  ```
  Expected: Program runs (if applicable)

### Security Check

- [ ] **No API keys in code**
- [ ] **No passwords in code**
- [ ] **No sensitive data in examples**
- [ ] **`.env` files are in `.gitignore`**
- [ ] **No personal data in documentation**

### Legal Compliance

- [ ] **License allows publication**
- [ ] **No copyrighted code without permission**
- [ ] **Dependencies are compatible licenses**
- [ ] **Attribution is correct**

---

## ⚠️ STOP! Before Publishing

Review these questions:

1. **Is the version number correct?** (0.1.0)
   - [ ] Yes

2. **Have you tested the examples?**
   - [ ] Yes

3. **Is the documentation complete?**
   - [ ] Yes

4. **Are all changes committed?**
   - [ ] Yes

5. **Is the GitHub repository public and accessible?**
   - [ ] Yes

6. **Do you have a backup?**
   - [ ] Yes

7. **Are you ready for this to be permanent?**
   - [ ] Yes (versions cannot be deleted!)

---

## 🎯 Publication Steps

Once ALL items above are checked:

### Step 1: Push to GitHub
```bash
git push origin main
git push origin v0.1.0
```

### Step 2: Publish to crates.io
```bash
cargo publish
```

### Step 3: Verify Publication
- [ ] Visit https://crates.io/crates/hartbeat
- [ ] Check https://docs.rs/hartbeat
- [ ] Test: `cargo install hartbeat`

### Step 4: Create GitHub Release
- [ ] Go to GitHub → Releases → New Release
- [ ] Select tag: v0.1.0
- [ ] Title: "v0.1.0 - Initial Release"
- [ ] Copy CHANGELOG.md content
- [ ] Publish release

### Step 5: Announce
- [ ] Reddit: r/rust
- [ ] Rust Users Forum
- [ ] Rust Discord
- [ ] Twitter/X
- [ ] Personal blog/website

---

## 🐛 If Something Goes Wrong

### Failed Publication

If `cargo publish` fails:
1. Read the error message carefully
2. Fix the issue
3. Run checks again
4. Don't panic - you can retry

### Wrong Information Published

If you publish with wrong info:
1. **YANK** the version immediately: `cargo yank --vers 0.1.0`
2. Fix the issues
3. Increment version to 0.1.1
4. Publish the corrected version

### Name Already Taken

If the crate name is taken:
1. Choose a new name
2. Update Cargo.toml
3. Update all documentation
4. Start checklist again

---

## 📞 Support

If you need help:
- Cargo Book: https://doc.rust-lang.org/cargo/
- Rust Users: https://users.rust-lang.org/
- Rust Discord: https://discord.gg/rust-lang

---

## ✅ Final Sign-Off

**I have reviewed all items in this checklist and confirm:**

- All checkboxes are checked ✓
- All tests pass ✓
- Documentation is complete ✓
- Code is clean ✓
- Repository is ready ✓
- I understand this publication is permanent ✓

**Signature:** _________________  
**Date:** _________________

---

**Ready to publish?** Run: `cargo publish` 🚀

**Good luck!** 💓