# Publishing the course

Use the **Livre et site** workflow in GitHub Actions. Normal pushes to main update Pages. Only a new version tag runs the release job. Tag builds leave Pages unchanged.

## Rehearse without publishing

Select **Run workflow**, choose main and fill **preview** with the proposed tag, for example `v1.0.0-rc.2`. A nonempty preview skips Pages deployment. Download the artifact named books followed by the run ID and attempt. GitHub retains it for seven days. The URLs in these preview PDFs become usable after publication. Both book ZIPs already contain the matching projects.

An empty preview on main runs the normal Pages deployment. Pull requests check a temporary version without uploading a release. Neither case creates a tag.

## Publish from the reviewed commit

Before tagging, review the [changelog](../CHANGELOG.md) and [RC2 notes](RELEASE-v1.0.0-rc.2.md). The following example is for RC2. For later editions use a new version throughout. Run the first block after merging the documentation PR.

```bash
git switch main
git pull --ff-only origin main
git status --short
git log -1 --oneline origin/main
git ls-remote --tags origin refs/tags/v1.0.0-rc.2
```

Check that the working tree is clean and the tag lookup succeeded with no output. Confirm the [workflow on main](https://github.com/apajon/rust-for-python-developers/actions/workflows/pages.yml) succeeded for the displayed commit. Tag that exact remote-tracking commit.

```bash
git tag -a v1.0.0-rc.2 -m "Second release candidate: guided Rust labs and Python integration" origin/main
git push origin refs/tags/v1.0.0-rc.2
```

Supported tags are vX.Y.Z and vX.Y.Z-alpha.N, vX.Y.Z-beta.N or vX.Y.Z-rc.N. Numeric components have no leading zeroes and the full tag is limited to 48 characters. Build metadata is excluded. Prereleases never take the Latest badge on GitHub. GitHub applies its default ordering to stable editions. The README badge includes previews.

The release description includes download links and GitHub-generated changes. The editorial notes live in the tagged repository. To include them in the description, append them in the GitHub release editor after publication, preserving the generated links.

The workflow uses the built-in GitHub token. Only the release job requests contents write access. It downloads the artifact by ID, verifies checksums, resolves the remote tag to a commit and compares it with the manifest. GitHub generates the change notes and the workflow adds both book links. Restrict creation of version tags to release maintainers using repository rulesets where appropriate.

## What to verify

Open the Releases page. Check the prerelease flag and the two language links. Expect eleven attached files in addition to GitHub’s automatic source archives.

- Two complete book ZIPs with HTML, PDF, exercises, solutions and the ownership kit.
- Four separate printable PDFs.
- Three ZIPs for exercises, solutions and ownership experiments.
- manifest.json with the tag, source commit, repository and hashes, plus SHA256SUMS covering the nine downloads and manifest.

In a fresh directory containing all eleven downloads, run `shasum -a 256 -c SHA256SUMS` on macOS or `sha256sum -c SHA256SUMS` on Linux. Checksums detect damaged downloads. They are not a signature.

If a build fails before publication, fix the problem or rerun a transient failure. If upload is interrupted, inspect draft releases before retrying. The workflow does not overwrite an existing release. Publish corrections under a fresh tag. Deleting or moving a tag does not trigger publication.

## Local rehearsal

Use a clean checkout with the dependencies listed in .github/workflows/pages.yml. From the repository root, run the following commands in addition to the lab suites for a complete release check.

```bash
python publish.py
python tools/test_books.py
python tools/test_release.py
python tools/test_print.py
python tools/package_release.py v1.0.0-rc.2
python tools/test_package.py dist/v1.0.0-rc.2
```

Use an empty output directory for each attempt. The last command replaces GitHub CLI with a local test double and checks success, a changed tag target and a damaged archive. It never publishes.
