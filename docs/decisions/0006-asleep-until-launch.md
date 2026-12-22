# 0006. Asleep until launch

## Context

The workflows carried over from Rustyard run on a schedule, publish and deploy. RattleYard has not launched.

## Decision

Scheduled, publishing and deploying workflows need the repository variable `RATTLEYARD_LIVE=true` or a manual start.

## Consequences

- Nothing publishes or deploys by itself before launch.
- Launching includes setting the variable.
- The workflow files gain this condition in step 4. Until then they do not have it, so do not push them to an enabled repository expecting them to sleep.
