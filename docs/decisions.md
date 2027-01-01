# Decisions

- Debugging uses the GDB adapter built into Zed, through a debug locator. An own adapter, as in the VS Code extension, would be a second program to ship, for prettier values only.
- A test task takes the file, with a second one for the whole project, because a task cannot look for the `main.sn` above a file.
- The tests fetch the grammar at the pinned commit themselves, so the pin has one home.
- No `~/.local/bin` fallback: an extension cannot look outside the project, and Zed searches the `PATH` of the login shell.
