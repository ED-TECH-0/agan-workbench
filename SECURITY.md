# Security and privacy

Use this preview only with trusted folders and model services. Report problems privately via GitHub security reporting when available. Exclude keys, private code and real prompts from public issues.

| Risk | Controls | Residual exposure |
|---|---|---|
| Untrusted model output | Text rendering, strict operation types, budget and no process launcher | Incorrect answers, misleading code and deceptive text |
| Accidental network transfer | Explicit online consent, loopback validation, distinct keys and no redirects | User-approved services may retain or forward input |
| Sensitive file content | One selected file, size limit, approval, path restrictions in CLI | Filename checks cannot identify every secret. Concurrent filesystem changes and hard links are outside the trust model |
| History disclosure | Local persistence opt-in, separate agent requests | Saved sessions are unencrypted. Changing chat providers resends prior turns after consent |
| Supply chain | Locked builds and SHA-256 downloads | Checksums do not authenticate the publisher. Preview artifacts are unsigned |

Never supply high-value credentials to untrusted provider software. Disable session saving to remove the saved conversation list. Prompt text may be retained by shell history or the model provider. This preview has no hardened sandbox.
