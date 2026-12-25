# 0006. Asleep until launch

## Context

The workflows carried over from Rustyard run on a schedule, publish and deploy. RattleYard has not launched.

## Decision

Nothing publishes, deploys or runs on a schedule unless the repository variable `RATTLEYARD_LIVE` is `true`, or someone starts it by hand. The same holds for the New app check of a pull request. The website also needs `RATTLEYARD_SITE` to be `true`, because it needs a domain of its own.

## Consequences

- Nothing publishes or deploys by itself before launch.
- CI, the dependency check, the check of the workflows and the Registry build of a pull request still run.
- Launching includes setting the variable ([launch guide](../guides/launch.md)).
- A test checks that nothing starts by itself before launch.
