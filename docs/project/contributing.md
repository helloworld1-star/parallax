# Contributing

Pick a task from [Wave issues](../wave-issues.md) or the repository's issue list,
then follow [Setup and environment](../developer/setup.md).

* One focused change per pull request, with
  [Conventional Commit](https://www.conventionalcommits.org) messages.
* Write `Closes #<issue>` in the pull request.
* Analysis changes need a test. If they depend on host behaviour, test with real
  contract Wasm.
* If the model changes, update the README, these docs and the module docs in
  `src/graph.rs`.
* Never commit keys or `.env` files.

The full text is in
[CONTRIBUTING.md](https://github.com/helloworld1-star/parallax/blob/main/CONTRIBUTING.md).
