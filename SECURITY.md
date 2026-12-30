# セキュリティポリシー / Security policy

## 脆弱性を非公開で報告する

hasami の脆弱性は GitHub の **Security → [Report a vulnerability](https://github.com/owayo/hasami/security/advisories/new)** から非公開でお知らせください。公開 Issue やプルリクエストに詳細を書かないでください。

報告には OS、hasami の版と入手先、影響、最小限の再現手順を含めてください。辞書に関係する場合は辞書名と版もお知らせください。入力例には架空のデータを使い、実際のログ、認証情報、個人情報は添付しないでください。

セキュリティ修正は配布先ごとに最新版を対象とします。GitHub Releases では CLI や辞書などの配布物が対象です。crates.io、PyPI、RubyGems では `hasami-nlp` を対象とします。

## Report a vulnerability privately

Use **Security → [Report a vulnerability](https://github.com/owayo/hasami/security/advisories/new)** on GitHub. Keep the details out of public issues and pull requests.

Include your OS, the hasami version, where you obtained it, the impact, and the shortest steps that reproduce the problem. For dictionary issues, include the dictionary name and version. Use synthetic examples and omit real logs, credentials, and personal information.

Security fixes cover the latest version on each distribution channel. This includes the CLI, dictionaries, and other assets on GitHub Releases, as well as the `hasami-nlp` package on crates.io, PyPI, and RubyGems.
