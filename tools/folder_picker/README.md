# Windows folder tools for WindCraft 2.5.0

The Windows tools are optional. A fresh install with a write grant can save directly to **Approved folder** or a named **Subfolder**. The shortcuts can locate either destination after the first successful save. The folder manager resolves the relative name inside the approved folder supplied by SolidCraft. The plugin never needs to read that directory.

**Change WindCraft folder.exe** shows the approved root and the active quick-save location. Use **Open** to see saved projects. Choose **Browse…** or paste a local folder, then **Use this folder** and confirm. Existing files stay in place. Close and reopen Export plates to refresh the dialog.

**Open latest in Snapmaker Orca.exe** opens the most recent unmodified, numbered WindCraft U1 project in the active quick-save folder. It checks the filename checksum and the WC2 project metadata. For a portable export open the numbered project folder and import one 3MF per plate with the selected slicer. Use File → Open for edited projects or one-off exports in other locations.

Keep both executables beside the reviewed WindCraft-2.5.0.zip. The installed SolidCraft 0.78 CLI must match the build. After a SolidCraft update, select the reviewed CLI or use the tools supplied for the new version. To change the folder in SolidCraft directly, review the same package in Preferences → Plugins → Install plugin… and change the plates folder. Reopen Change WindCraft folder and confirm the approved folder to refresh the saved location.

## Building and testing

Run these commands from the source root in Windows with Python 3.11 or later. They use the system .NET Framework compiler, preferring Visual Studio Build Tools for reproducible output.

    python tools/folder_picker/build.py --zip <zip> --archive <archive-sha256> --approval <approval-hash> --cli <solidcraft-cli.exe> --out <release-directory>
    python tests/folder_picker.py --zip <zip> --archive <archive-sha256> --approval <approval-hash> --cli <solidcraft-cli.exe> --render

The two package hashes come from the reviewed plugin.install dry run. The matching CLI SHA-256 is pinned in build.py. The release executables accept a read-only smoke check with --check ISOLATED_PROFILE SOLIDCRAFT_CLI. The profile must have separate plugins, settings, local, roaming and temp directories. The test script creates this profile, injects a failed settings save, verifies restoration and optionally renders an offscreen preview to tools/folder_picker/build/form.png.

The manager checks plugin.list and plugin.grants and only runs the matching WindCraft package. A different root requires an explicit confirmation, a dry run and a replacement of the same approved ZIP. This keeps only the write-only plates grant and the existing fuel and memory budgets. If the refreshed folder preference fails, the manager restores the earlier grant only when it can verify that the user settings and permissions have not changed in the meantime. It can repair an empty or stale preference for the already approved folder without reinstalling.
