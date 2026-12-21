# Publishing a release (and how auto-update works)

The app checks `https://github.com/CyberSecPwnerrr/SearchAnything/releases/latest` when it starts.
If the release tag is newer than the running version, it downloads the file named **`SearchAnything.exe`** from that release and offers a one-click restart.

## Steps

1. Change `version` in `Cargo.toml`, for example `1.3.0`.
2. Commit and push.
3. Tag and push the tag:

```bash
git tag v1.3.0
git push origin v1.3.0
```

The **Release** workflow builds the Windows exe and attaches `SearchAnything.exe` and `SearchAnything-windows-x64.zip` to a new GitHub release. It refuses to publish when the tag does not match the `Cargo.toml` version, because the updater compares those two numbers.

## Notes

- Updates are downloaded only from `github.com/CyberSecPwnerrr/SearchAnything/`.
- When the app is installed in Program Files, the installer grants your user write access to that folder so updates apply silently. If Windows still denies access, an administrator prompt appears.
- The old exe is renamed to `SearchAnything.exe.old` during the swap and deleted on the next start.
