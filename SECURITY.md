# Security

[Po polsku](#po-polsku)

## Reporting a vulnerability

Please do not open a public issue. Use the private form: [Security → Report a vulnerability](https://github.com/external-user-84/radiopyra/security/advisories/new). Only the maintainers see it.

Tell us the version and the system, what the problem is and what can be done with it, and how to repeat it.

## Supported versions

Fixes go into the newest version. On Windows the program offers it by itself; elsewhere it shows a link.

## How the program protects you

- **Station database:** signed on our server every night (Ed25519). The program installs it only when the signature and the checksum match.
- **New versions:** announced in a file signed with a separate key that is not kept on any server. The installer comes from GitHub Releases and starts only when its size and SHA-256 match the signed announcement, and only after a click.
- **Releases** are built by [GitHub Actions](.github/workflows/release.yml) from the code in this repository, with checksums in `SHA256SUMS.txt`.
- **Connections** use HTTPS with certificates checked by the operating system wherever the other side offers it. Many radio stations still broadcast over plain HTTP; those streams are not encrypted.
- **Proxy passwords** are kept in the system's password store.

## Po polsku

Lukę zgłoś prywatnie: [Security → Report a vulnerability](https://github.com/external-user-84/radiopyra/security/advisories/new), nie w publicznym zgłoszeniu. Podaj wersję i system, na czym polega problem i jak go powtórzyć. Może być po polsku. Poprawki trafiają do najnowszej wersji.
