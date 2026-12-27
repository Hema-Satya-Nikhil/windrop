# Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

## English

**Current status:** release installers are signed with SignPath's test certificate, which Windows does not trust yet, so SmartScreen may still warn. Releases switch to the SignPath Foundation certificate once it has been issued. Windows will then show **SignPath Foundation** as the publisher.

### What is signed

The installer `Windrop-<version>-setup.exe` distributed via [GitHub Releases](https://github.com/HEMA-SATYA-NIKHIL/Windrop/releases) and the official website [Windrop.windrop.dev](https://Windrop.windrop.dev/en/) — the only official download channels. It is built from this repository by [GitHub Actions](../.github/workflows/build.yml), which submits it to SignPath. SignPath holds the private key for the installer's certificate; it is never in the repository or on a maintainer's computer.

During installation, Windrop also creates a certificate on your own PC for its small register-proxy driver and then deletes the private key. That certificate is separate from this policy; see the [user guide](USAGE.md).

### Team roles

- **Committers:** [@HEMA-SATYA-NIKHIL](https://github.com/HEMA-SATYA-NIKHIL), [@Futaoj](https://github.com/Futaoj)
- **Reviewer:** [@HEMA-SATYA-NIKHIL](https://github.com/HEMA-SATYA-NIKHIL). Pull requests from anyone else are reviewed before they are merged.
- **Approver:** [@HEMA-SATYA-NIKHIL](https://github.com/HEMA-SATYA-NIKHIL). Signing requests for the release certificate are approved by hand, one release at a time.

### Privacy policy

This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it. Every connection it can make, including the update check that is on by default and can be turned off, is listed in the [privacy policy](PRIVACY.md). Bundled third-party components are listed in the [credits](CREDITS.md).

### Report a problem

If an installer has an invalid signature or seems to have been tampered with, do not run it, and [open an issue](https://github.com/HEMA-SATYA-NIKHIL/Windrop/issues).