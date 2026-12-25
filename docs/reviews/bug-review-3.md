# Bug review 3

Looked at the commits `8d6506a..ad8f7a5`. 5 findings, all accepted. Status as of 24 December 2026: all fixed.

| # | Found | Decision | Status |
|---|---|---|---|
| 1 | The New app check could not work in a private repository: three jobs checked out the code with no permission to read it. The launch would have stopped there | Those jobs get the scripts they need from the first job, so the jobs that handle other people's code still get no token | Done in `50577f8` |
| 2 | A run by hand was green when the sandbox or the red flags had found something | Count what they found, and list it under the open points. In a run by hand the owner is the one who reads it | Done in `50577f8` |
| 3 | The sandbox passed a program that could not start | Judge a start by one rule, shared with the install tests | Done in `50577f8` |
| 4 | Two manifest fields, `[install.windows]` or `[install.macos]` and `[packages]`, could offer a file nobody had scanned | The registry's validation refuses them for applications | Done in `521deb7` |
| 5 | The `[[accept]]` entry an alert printed could not be pasted | Print it as a block that can be, from one function | Done in `d7a1f26` |

## Found sound

- The [one-file rule](../decisions/0010-one-app-one-file.md).
- Nothing starts before the [launch switch](../decisions/0006-asleep-until-launch.md) is set.
- A build for publishing refuses to start from an index that was not published.
- A release ends in a draft.
- No key reaches code from a pull request.
