# Local Git and publication

If the workspace was produced with read-only Git metadata, clone the supplied local bundle elsewhere to recover the `main` history. The bundle contains source history only.

```sh
git clone -o bundle /path/to/void-main.bundle void-source
cd void-source
git log --oneline
```

On a normal checkout with GitHub access, use the following sequence after inspecting the tracked files, history and Git identities. Substitute the authenticated account as needed. If the name query returns a repository, inspect ownership and history before continuing.

```sh
gh auth login -h github.com
gh auth status -h github.com
owner=$(gh api user --jq .login)
gh api "repos/$owner/void-sandbox-manager"
```

If GitHub returns 404 for that name, review the history for accidental secrets and local data, then create the repository and push the existing branch.

```sh
gh repo create "$owner/void-sandbox-manager" --public --source=. --remote=origin --push \
  --description "Local-first browser environment manager for Chromium and Firefox"
gh repo edit "$owner/void-sandbox-manager" --enable-issues \
  --add-topic rust,chromium,firefox,browser,sandbox,privacy,linux,wayland,browser-testing
gh label create security --color B60205 --description "Security-sensitive change"
gh label create platform --color 0052CC --description "Platform integration"
gh label create testing --color 0E8A16 --description "Test coverage or acceptance"
gh api "repos/$owner/void-sandbox-manager/milestones" -f title="0.1 Linux MVP"
gh api "repos/$owner/void-sandbox-manager/milestones" -f title="0.2 Engine management"
gh issue create --title "Verify Linux browser isolation" --label testing --milestone "0.1 Linux MVP" \
  --body "Run the two-engine acceptance suite and confirm shutdown and cookie isolation on Linux."
gh issue create --title "Detect installed browser versions and capabilities" --label enhancement --milestone "0.2 Engine management" \
  --body "Track VOID-007 in TODO.md."
```

Evaluate private vulnerability reporting in the GitHub settings after creation.
