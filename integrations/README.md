# Integrations

Each one is a small program that tells the robot *that* something happened, never *what*. Start `buho sim` (or `buho daemon` with a robot) and try one.

| | Shows | Try it |
| --- | --- | --- |
| [Claude Code](claude-code/README.md) | Busy, needs an answer, done, failed; several sessions at once | `claude --plugin-dir integrations/claude-code/plugin` |
| [`badges.py`](badges.py) | The red number on a Dock icon grew: Outlook, Teams, Slack, Mail, every other app. Mac only | `python3 integrations/badges.py` |
| [`music.py`](music.py) | A note and a short groove when music starts and at every new song, in Apple Music or Spotify. A pat can pause or skip. Mac only | `python3 integrations/music.py` |
| [`github.py`](github.py) | GitHub Actions of a repository, and requests for a review | `python3 integrations/github.py --reviews` |
| [`watch.py`](watch.py) | Runs tests or a build again when a file changes | `python3 integrations/watch.py -- cargo test` |
| [`pomodoro.py`](pomodoro.py) | 25 minutes of work, a break, a pat to go on | `python3 integrations/pomodoro.py` |
| any command | Busy, then done or failed | `buho run -- make` |

They need Python 3.9 and nothing else (`github.py` also needs the `gh` program, signed in). Stop them with Ctrl C.

## Write your own

In a shell script one line is enough: `buho state done --source backup`. For more, copy [`template.py`](template.py): it has the four rules at the top and one function to change.
The SDKs are in [`sdk/typescript`](../sdk/typescript/README.md) and [`sdk/python`](../sdk/python/README.md). `python3 -m unittest discover -s integrations/tests` runs each
integration against a simulated robot; add yours there.

## Mail and chat: what is possible, and what it costs

| Where you read your mail | How | Limits |
| --- | --- | --- |
| **App on the Mac** (Outlook, Teams, Slack, Mail) | `badges.py`. The default, because it needs no permission, no password and sees no mail | The app has to run with its badge switched on. It knows only the number: no sender, no "only from my boss". If you read one mail while another arrives, the number stays and nothing happens |
| **In the browser** | Install the page as an app (Safari: File, Add to Dock; Chrome: Install page as app). If the page then has a badge, `badges.py --list` shows its name, and `badges.py <name>` watches it | Whether there is a badge is decided by the page. Not tested here with Outlook. A normal tab has none |
| **On another computer** | The robot belongs on the USB port of that computer, with the daemon there | Tested on a Mac only. `badges.py` is for the Mac; for Windows somebody has to write the part that reads the number. The daemon takes nothing over the network, on purpose |
| **Signed in to the mailbox** (Microsoft Graph, IMAP) | Not included | It can do more, for example filter by sender. For a company mailbox it needs an app registration and usually the approval of the administrator, and then a program on your desk holds a key to your mail. **Ask your employer first** |
| Reading the notification database of macOS | Not included, please do not add it | It needs full disk access and has the text of every message of every app |

`music.py` asks the app with AppleScript, and only while the app runs. macOS asks once whether your terminal may control that app. It reads whether something
plays and the number of the song, which it needs to notice a new one and keeps to itself; no title, no artist. It was tested with stand-ins for both apps, not
with the apps themselves: nobody has tried it with Music or Spotify yet.

Tested with a real badge on macOS 27.3, set by a small test app (`tests/badge_app.swift`). Outlook, Teams and Slack were not installed on that Mac: they use the same Dock badge, but
nobody has tried them yet.

## Always on

Nothing starts by itself. `buho install login` writes a login item for the daemon and says how to switch it on; `buho uninstall login` takes it away. For an integration, start it
in a terminal, or from a login item of your own.
