# The daemon

`buho daemon` owns the USB port. `buho sim` is the same program with a simulated robot. Everybody else talks to it over HTTP on `127.0.0.1:47174`.

You rarely need this page: `buho state done --source x` works in every shell script, and there are SDKs for [TypeScript](../../sdk/typescript/README.md) and
[Python](../../sdk/python/README.md).

```sh
TOKEN=$(cat ~/.config/buho/token)
curl -H "Authorization: Bearer $TOKEN" 127.0.0.1:47174/v1/do -d '{"do":"state","state":"done","source":"curl"}'
```

| Request | |
| --- | --- |
| `POST /v1/do` | One command of the [protocol](protocol.md), or a list of up to 32. All are checked before the first one is sent. `{"ok":true,"robot":true}`: a robot got it. States are also taken without a robot (`"robot":false`) and are sent when one is plugged in; raw commands then give 503. A mistake gives 400 with `error`, `code`, `about` |
| `GET /v1/status` | Robot, its fresh report, every state that stands, settings |
| `POST /v1/settings` | `mute`, `still`, `bright`, `quiet_hours` (`"22:00-07:30"` or empty). Kept in `~/.config/buho/settings.toml` |
| `GET /v1/events` | Never ends. One JSON object per line: first `status`, then the events of the robot and `{"ev":"robot","connected":false}` |
| `GET /v1/ws` | Both directions on a WebSocket. Subprotocols `buho.v1` and `token.<token>`. Each text is a command or a list; the answer has `"ev":"answer"` and your `id` |
| `POST /v1/sim/touch` | Simulator only: `{"down":true}` puts a hand on the head |

`BUHO_HOME` moves the folder `~/.config/buho`, `BUHO_PORT` the port. That is how the tests run beside your own robot.

## Who can use it

Only programs of your own user on this computer.

- It listens on 127.0.0.1 and nowhere else. There is no option to change that.
- Every request needs the token. It is in a file that only you can read (mode 0600), new for each computer.
- A web page cannot use it, also not one that knows the port. The `Host` has to be this computer, an `Origin` has to be the simulator page itself, there are no CORS headers, and
  WebSockets are checked the same way. `crates/buho/tests/end_to_end.rs` tries all of these.
- What it does not protect against: another program that runs as you. That one could read your mail anyway.

## Without a daemon

`buho state` and `buho hook` end silently with exit code 0 within 100 ms, whether the daemon is missing, not installed or hangs. A test measures it, start of the program
included. `buho state --strict` says what is wrong. Commands for people, such as `buho look`, always say it.
