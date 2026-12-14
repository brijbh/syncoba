# Syncoba

**Sync. Copy. Back up.**

Created and maintained by [Brijesh Bhaskaran](https://github.com/brijbh) · [brijeshb@gmail.com](mailto:brijeshb@gmail.com)

Syncoba is a planned open-source desktop app for moving large collections of files between computers, drives and cloud storage.

Choose what you want to do in a sentence, see what will happen to your files, then start the transfer. Each destination has its own progress and recovery state.

> **Design stage** · The visual design is frozen. The engineering specification is under review. There is no installable release yet.

![Syncoba home screen design with a backup from Laptop to Server](docs/assets/home.png)

[Quick start](docs/QUICK-START.md) · [Programming constitution](CONTRIBUTING.md) · [Error guide](docs/ERROR-CATALOG.md)

## Try the interactive design

[Download the prototype](prototype/Syncoba.html) using **Download raw file**, then open the HTML locally. [Review the sample scenarios and proposed scope](docs/PROTOTYPE.md). All transfers are simulated.

## Start here

Read the [product requirements](docs/PRD.md), then review the [open decisions](docs/DECISIONS.md) and [acceptance tests](docs/ACCEPTANCE-TESTS.md). The screenshot uses illustrative locations and counts.

## Documentation

| Area | Documents |
|---|---|
| Product | [Vision](docs/PRODUCT-VISION.md) · [Requirements](docs/PRD.md) · [Feature matrix](docs/FEATURE-MATRIX.md) · [Decisions](docs/DECISIONS.md) |
| Experience | [UX flows](docs/UX-FLOWS.md) · [Design system and logo](docs/UI-DESIGN-SYSTEM.md) · [Screens](docs/UI-SCREENS.md) · [Reports](docs/REPORTING.md) |
| Engineering | [Architecture](docs/ARCHITECTURE.md) · [Transfer engine](docs/TRANSFER-ENGINE.md) · [Data integrity](docs/DATA-INTEGRITY.md) · [Security](docs/SECURITY.md) |
| Quality | [Errors and recovery](docs/ERROR-CATALOG.md) · [Performance](docs/PERFORMANCE.md) · [Acceptance tests](docs/ACCEPTANCE-TESTS.md) |
| Delivery | [Development plan](docs/DEVELOPMENT-PLAN.md) · [Agent instructions](AGENTS.md) |

## License

Syncoba Desktop and the interactive prototype are licensed under the [GNU General Public License, version 3 only](LICENSE) (`GPL-3.0-only`). Third-party components retain their own licenses.

## Project and community

Syncoba began with a simple need: keep a development folder on one computer backed up to another, including work that has yet to be committed to Git. The design grew to support large transfers across several locations while making it clear what happens to each copy.

[Creator](AUTHORS.md) · [Contributors](CONTRIBUTORS.md) · [Governance](GOVERNANCE.md) · [Planned milestones](docs/DEVELOPMENT-PLAN.md)

For general questions and design feedback, [open an issue](https://github.com/brijbh/syncoba/issues) or contact the maintainer. Keep private file details out of public discussions. See [security reporting](SECURITY.md) for sensitive concerns.
