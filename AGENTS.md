# Working on Syncoba

Read [the decision register](docs/DECISIONS.md), [requirements](docs/PRD.md) and [development plan](docs/DEVELOPMENT-PLAN.md) first. The product owner approved autonomous v0.1 implementation on 14 December 2026. See DEVELOPMENT-STATUS.md for scope and evidence.

- Keep approved decisions distinct from proposals. Update matching acceptance cases when requirements change.
- Use disposable local roots, test credentials and synthetic data. Keep personal paths, hostnames, identifiers, secrets and real transfer reports out of commits.
- Keep file access in the native core and enforce scope on every mutation. Cover cancellation, retry, crash recovery and competing changes.
- Record the exact checks run and identify untested platforms. Never describe a mockup or proposed benchmark as a working feature or measured result.
- After approval, own routine engineering, tests and fixes within scope. Ask for product decisions or necessary access when genuinely blocked. Keep releases and real-data operations separately authorized.

Follow the [programming constitution](CONTRIBUTING.md) for naming, modularity, comments, error recovery, reusable interfaces and review. Apply its checklist before declaring a change complete.
