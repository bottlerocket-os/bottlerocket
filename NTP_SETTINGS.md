# NTP settings

The `settings.ntp` settings tell the host which time servers to synchronize
its clock with. The default configuration does not change.

## Time servers

You can give `settings.ntp.time-servers` as a list of URLs. The host uses each
URL as a pool, which is a DNS name that can resolve to several servers.

```toml
[settings.ntp]
time-servers = ["169.254.169.123", "2.amazon.pool.ntp.org"]
options = ["iburst"]
```

You can also give `settings.ntp.time-servers` as a list of server objects. Use
this form to set the class or the options of each server.

```toml
[settings.ntp]
options = ["iburst"]

[[settings.ntp.time-servers]]
address = "169.254.169.123"
class = "server"
options = ["prefer", "minpoll 4", "maxpoll 4"]

[[settings.ntp.time-servers]]
address = "time.aws.com"
class = "pool"
```

This configuration renders these lines:

```text
server 169.254.169.123 iburst prefer minpoll 4 maxpoll 4
pool time.aws.com iburst
```

Each server object has these fields:

- `address` is the URL of the time server. It is required.
- `class` is `server` for a single server or `pool` for a DNS name that can
  resolve to several servers. The default is `server`.
- `options` are options for this server only. The default is no options.

A list must contain only URLs or only server objects. To change one server,
set the complete list again. If you set the list to `[]`, the host uses no time
servers.

## Options

`settings.ntp.options` apply to every time server in both list forms. The host
adds the options of a server object after the shared options. If a server
option has the same name as a shared option, the server option is used. Write
each option as it appears in the NTP configuration, for example `minpoll 4`,
not `minpoll = 4`.

## Downgrade

If you downgrade to a release before 1.72.0, the host changes the NTP settings
so that the older release can read them:

- A list of server objects becomes a list of their addresses. The older release
  uses every address as a pool, so the class of each server is lost.
- `settings.ntp.options` becomes the options that every server has, after the
  host adds the shared options to the options of each server. Options that only
  some servers have are lost.

Option names are compared without case, but their values must match exactly.
For example, `minpoll 4` and `minpoll 04` do not match. If an option is not
known or does not have its value, `settings.ntp.options` becomes `[]`.

If a server object does not have a string address, the downgrade stops with an
error, so that no time server is removed without notice. A list of URLs and an
empty list do not change.
