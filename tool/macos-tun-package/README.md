# Privileged macOS TUN package — isolated development
The regular preview remains system-proxy-only. This package installs the app and
narrow native daemon under fixed root-owned paths, never using an AppleScript
root-shell or writable configuration script. Apple's Installer must request
administrator consent. The daemon itself creates no tunnel until a verified
installed app connects and requests a session.

The package refuses all existing app/daemon/socket paths or unsafe parent
ownership. It never silently upgrades over another version and never modifies
an existing ancestor's permissions. Cleanup and upgrade/uninstall need distinct
acceptance. Production build requires an existing Developer ID Application and
Installer identity explicitly provided by the owner; CI uses ad-hoc code signing
only for an isolated package installation and cannot represent notarized release.
Notarization/stapling, ordinary-user consent, real signed launch/Gatekeeper
acceptance, and full-device leak protection remain release gates.
