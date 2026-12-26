# Claude Code

The robot is busy while Claude works, looks at you when Claude asks for a permission or has a question, is happy when the answer is there, and hangs its head after an error.
Several sessions at once are kept apart.

## Install

`buho` has to be on the `PATH` or in `~/.cargo/bin`: `cargo install --path crates/buho`. Then one of these:

```sh
claude --plugin-dir integrations/claude-code/plugin                          # try it, for one session

claude plugin marketplace add ./integrations/claude-code                     # keep it, as a plugin
claude plugin install buho@buho

buho install claude                                                         # or without a plugin: hooks in ~/.claude/settings.json
```

`buho install claude` keeps everything that is already in the file and makes a copy, `settings.json.before-buho`. `buho install claude --print` only prints the settings, if you
prefer to paste them. `buho uninstall claude` takes them out again. Use the plugin or the settings, not both. New sessions have the hooks, old ones do not.

## What it reads

Claude Code gives a hook a lot: the prompt, the command, the path of the transcript. `buho hook claude` takes five fields and skips the rest: `session_id`, `hook_event_name`,
`notification_type`, `tool_name`, `error`. The robot gets the first eight characters of the session, a state, and for a question the name of the tool. A test sends the word SECRET
through every other field.

It cannot disturb Claude: the hooks run in the background (`"async": true`), print nothing, always end with exit code 0, and end after 0.4 s whatever happens. It never answers a
permission for you.

| Claude Code says | The robot |
| --- | --- |
| `UserPromptSubmit` | busy |
| `PermissionRequest`, `PreToolUse` of `AskUserQuestion` and `ExitPlanMode`, some `Notification`s | needs you |
| `PostToolUse`, `PostToolUseFailure` | that question is answered, busy again |
| `Stop` | done |
| `StopFailure` | failed; with a clock when it is the usage limit |
| `Interrupt`, `SessionStart`, `SessionEnd` | forgets the session |

## Limits

- **After you allow a command the robot goes on asking until the command has ended.** Claude Code has no event for "allowed". A pat on its head stops it.
- In auto mode, the default since some versions, Claude Code decides most permissions itself. Then the robot asks only when Claude really asks you.
- With `claude -p`, hooks that still run at the end are stopped, so the last "done" can be missing.
- **Desktop app:** the Code tab runs Claude Code with the plugins and settings of your user, so it should work there too; not tried. The normal chat has no hooks: nothing to connect.
- **Claude Code on the web** runs on another computer and does not know your settings.

Checked on 2026-12-25 with real sessions of Claude Code 2.1.358 with the plugin, an empty configuration and a stand-in for the API on the same computer
(`integrations/tests/slow_test_real_programs.py`): busy; a permission question for `Bash`, the robot asks; Escape, it is calm; the end. The other rows of the table were tested with
the input that the documentation describes.
