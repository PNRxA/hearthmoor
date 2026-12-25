# Hosting a Hearthmoor server

One process, one port, one save file. The world keeps running while nobody is connected.

## Docker

```sh
docker compose up -d --build   # builds the server and listens on port 7777
docker compose logs -f
docker compose down            # says goodbye to everyone and saves
```

Settings go in a `.env` file next to `docker-compose.yml`:

```sh
HEARTHMOOR_NAME=The Old Country
HEARTHMOOR_PASSWORD=something long
```

All variables [below](#settings) work there, except `HEARTHMOOR_BIND`, `HEARTHMOOR_SAVE` and `HEARTHMOOR_LIBRARY`, which are fixed
inside the container. To listen on another port, set `HEARTHMOOR_PORT`.

The world lives in the `saves` volume. Maps, scenarios and mods go into a folder `library` next to `docker-compose.yml`, see
[below](#maps-scenarios-and-mods).

To update the server, get the new version and build it again. The world is saved and carries on:

```sh
git pull
docker compose up -d --build
```

## Without Docker

```sh
cargo build --release -p hm-server
./target/release/hearthmoor-server --name "The Old Country" --save saves/world.hearth
```

Stop it with Ctrl+C or SIGTERM; it saves before exiting. Restarting is safe while people play: their games wait for up to ten
minutes and return by themselves. After an update that changes the protocol they are asked to update first.

## Settings

Every flag has an environment variable. Flags win.

| Flag | Variable | Default | |
|---|---|---|---|
| `--bind` | `HEARTHMOOR_BIND` | `0.0.0.0:7777` | Use `[::]:7777` for IPv6 (on Linux this covers IPv4 too) |
| `--name` | `HEARTHMOOR_NAME` | `Hearthmoor` | Shown in the lobby |
| `--password` | `HEARTHMOOR_PASSWORD` | none | Prefer the variable: flags are visible in process lists |
| `--max-players` | `HEARTHMOOR_MAX_PLAYERS` | `32` | |
| `--save` | `HEARTHMOOR_SAVE` | `saves/world.hearth` | Created if missing |
| `--autosave` | `HEARTHMOOR_AUTOSAVE` | `120` | Seconds |
| `--grace` | `HEARTHMOOR_GRACE` | `30` | Seconds a disconnected ruler keeps control before a steward steps in |
| `--abandon-after` | `HEARTHMOOR_ABANDON_AFTER` | `7` | Days without a visit before a realm may be taken over, 0 for never. See below |
| `--connections-per-ip` | `HEARTHMOOR_CONNECTIONS_PER_IP` | `8` | Raise it for a LAN party behind one address |
| `--trust-proxy` | `HEARTHMOOR_TRUST_PROXY` | `false` | See below |
| `--seed` | `HEARTHMOOR_SEED` | random | New worlds only |
| `--size` | `HEARTHMOOR_SIZE` | `256` | New worlds only, 128 to 512 |
| `--ai-civs` | `HEARTHMOOR_AI_CIVS` | `5` | New worlds only |
| `--no-raiders` | `HEARTHMOOR_NO_RAIDERS` | `false` | New worlds only |
| `--map` | `HEARTHMOOR_MAP` | `continent` | New worlds only: `continent`, `islands`, `two_lands`, `highlands` |
| `--start-age` | `HEARTHMOOR_START_AGE` | `hearth` | New worlds only: `hearth`, `bronze`, `iron`, `crown`, `reason` |
| `--temperament` | `HEARTHMOOR_TEMPERAMENT` | `mixed` | New worlds only. Mood of the computer's realms: `gentle`, `mixed`, `fierce` |
| `--raider-might` | `HEARTHMOOR_RAIDER_MIGHT` | `usual` | New worlds only: `timid`, `usual`, `bold` |
| `--pace` | `HEARTHMOOR_PACE` | `normal` | New worlds only. How fast realms work and grow: `relaxed`, `normal`, `brisk` |
| `--wildness` | `HEARTHMOOR_WILDNESS` | `normal` | New worlds only. Floods, fires, storms and beasts: `gentle`, `normal`, `harsh`, or `off` for woods that never run out and weather that is only weather |
| `--protection` | `HEARTHMOOR_PROTECTION` | `15` | New worlds only. Minutes in which nobody may attack a newcomer, up to 240 |
| `--scenario` | `HEARTHMOOR_SCENARIO` | none | New worlds only. See [Scenarios](#scenarios) |
| `--library` | `HEARTHMOOR_LIBRARY` | `library` | Folder with maps, scenarios and mods made by players |
| `--mods` | `HEARTHMOOR_MODS` | none | New worlds only. Ids of mods, with commas between them |
| `--custom-map` | `HEARTHMOOR_CUSTOM_MAP` | none | New worlds only. Id of a map from the library |
| `--custom-scenario` | `HEARTHMOOR_CUSTOM_SCENARIO` | none | New worlds only. Id of a scenario from the library |
| `--join-code` | `HEARTHMOOR_JOIN_CODE` | off | Lets friends join with a code. See [Joining with a code](#joining-with-a-code) |
| `--hide-addresses` | `HEARTHMOOR_HIDE_ADDRESSES` | off | Hides the IP addresses of the server and of all who join with the code from each other. Slower. See [Hiding IP addresses](#hiding-ip-addresses) |
| `--lilypad-server` | `LILYPAD_SERVER` | the one it was built with | Another server for that, and then `--join-code` is not needed. `off` means no code at all |
| `--lilypad-identity` | `LILYPAD_IDENTITY` | the save with `.lilypad.key` after its name | File with the key behind that code, created if missing. One for each world |
| `--lilypad-seats` | `LILYPAD_SEATS` | three quarters of the seats | How many of them players with a code may take |

`RUST_LOG=hm_server=debug` shows more detail.

## Scenarios

`--scenario two_hearths` hosts one of the scenarios from the game's menu: `long_winter`, `golden_isles`, `high_walls`, `ploughless`,
`two_hearths` or `last_ember`. A scenario brings its own map, rivals and rules, so the other settings for new worlds are ignored.
Its clock starts when the first player founds a realm; until then the world stands still. Everybody who founds a realm within the
next two minutes takes part and is measured on their own. `two_hearths` is for two: the second player is given the town that waits
for them, however late they come, and both share one fate. Anyone else can join at any time and play along, without a medal and
without a part in anybody's result. The lobby says which it will be.

When it is over, the world goes on like any other and nothing starts by itself. To play again, stop the server and start it with a
new save file (`--save`).

## Maps, scenarios and mods

What players have made goes into the library, a folder that looks like this:

```
library/
  maps/our_valley.toml
  scenarios/the_long_pier.toml
  mods/ferry_tales/mod.toml ...
  mods/better_bread.hearthpack
```

It is the same as the game's own folder (Workshop, then "Open the folder"), so maps and scenarios can be copied from there. A mod may
stay a folder or the single file that the game exports. The file has to be called like the id of the mod.

An example, which also works without any library, because these come with the game:

```sh
hearthmoor-server --mods ferry_tales --custom-map four_rivers --save saves/rivers.hearth
```

- `--custom-map` replaces `--map` and `--size`. Everything else is set as usual. If all starting places are taken, newcomers settle
  wherever there is room.
- `--custom-scenario` brings its own map, its own rules and the mods it asks for. `--mods` adds more.
- A map or scenario inside a mod is called `mod/map`, for example `--custom-scenario my_mod/the_race`.
- The server checks all of it when it starts and names the file and the field if something is wrong.
- Players need not prepare anything. The lobby says what the world uses, and the game fetches what is missing from the server, at
  most 9 MB. It is data only, checked again on arrival, and used for this world alone.
- The world remembers its mods. If one of them is missing or has been changed since, the server refuses to start, says which one,
  and leaves the save alone. To update a mod, start a new world.
- A map or scenario is only needed for a new world. If its file is gone or broken later, the world that was made with it goes on, and the
  log says so.

[MODDING.md](MODDING.md) explains how all of these are made.

## Playing over the internet

Open TCP port 7777 in the firewall or router. Friends enter `your-address:7777` in the game.

Plain connections are not encrypted, so the password and the secret that identifies each player can be read on the way.
For anything beyond a LAN or VPN, put a reverse proxy with TLS in front. With [Caddy](https://caddyserver.com) that is:

```
hearthmoor.example.com {
    reverse_proxy 127.0.0.1:7777
}
```

Caddy fetches the certificate and passes WebSockets through by itself. Players then connect to `wss://hearthmoor.example.com`.

With nginx, pass the upgrade and the address on yourself:

```
location / {
    proxy_pass http://127.0.0.1:7777;
    proxy_http_version 1.1;
    proxy_set_header Upgrade $http_upgrade;
    proxy_set_header Connection "upgrade";
    proxy_set_header Host $host;
    proxy_set_header X-Forwarded-For $remote_addr;
}
```

Run the server with `--trust-proxy --bind 127.0.0.1:7777` in this setup. Without `--trust-proxy` all players seem to come
from the proxy's address and share one connection limit. Never use it when players can also reach the port directly: they could
then claim any address. If the proxy sends no `X-Forwarded-For`, the server warns once and all players share one limit; the
same goes for tunnels such as `ssh -R`.

In Compose, add Caddy as a second service, use `reverse_proxy hearthmoor:7777`, put `HEARTHMOOR_TRUST_PROXY=true` in
`.env` and remove the `ports` of the server.

## Joining with a code

With [Lilypad](https://github.com/PNRxA/lilypad), players can join with a short code instead of an address. No port has to be opened
and no certificate is needed: the way is encrypted from one end to the other, and players talk to your server directly where their
networks allow it. Ask for it with `--join-code`, or in a container with `HEARTHMOOR_JOIN_CODE=true`:

```sh
hearthmoor-server --name "The Old Country" --join-code
```

Released servers and images know the same Lilypad server as the released game. One that you build yourself, also with
`docker compose up --build`, knows none and says so: give it the address of one, of the form `host:port/key`, or take the released image:

```sh
hearthmoor-server --name "The Old Country" --lilypad-server lily.example.com:5459/the-key-it-prints
docker run -d -p 7777:7777 -v saves:/saves -e HEARTHMOOR_JOIN_CODE=true ghcr.io/pnrxa/hearthmoor-server
```

The code appears in the log, and stays the same as long as the file of `--lilypad-identity` does:

```
friends can join with the code 7K3M-QX9D
```

- Without `--join-code` and without an address, nothing of this happens and nobody is contacted. The same goes for the address `off`,
  whatever else is set.
- The ordinary port works at the same time, and goes on working if the Lilypad server is away or its address is wrong. The log says
  what is the matter. Players who are connected directly stay; new ones have to wait until it is back.
- **Keep the key with your backups, and to yourself.** For `world.hearth` it is the file `world.hearth.lilypad.key`. Without it there is
  another code, and whoever has it can pass for your server. In the container it lies in the `saves` volume, beside the world.
- **One key for each world.** Several worlds in one folder have a code each. If you rename a world, rename its key with it. If you copy a
  world, leave the key out, and the copy gets a code of its own. Of two servers with the same key in one folder, the second says so in
  the log and goes on without a code. In different folders nobody notices, and friends end up in either.
- The key may be on a disk that cannot be written to, such as a secret of a container. The server says that it cannot see then whether
  another one uses it as well, so that is up to you.
- Players with a code take three quarters of the seats at most, or as many as `--lilypad-seats` says. The rest is always free for those
  who come to the ordinary port. Whoever connects and then does not play makes room again after half a minute.
- After an update, a player whose game does not fit is told who has to update: they, or you.
- **Hearthmoor 0.2.1 and older cannot join a newer server with a code**, though they can still join by address. They are told to update.
  Newer games can join older servers. If you run a Lilypad server of your own, update that first (0.2.0 or newer): an older one lets those
  players read only that the host could not be reached.
- The limits per address (`--connections-per-ip` and the others) count every guest apart. `--trust-proxy` has no meaning for them.
- With a password, players with the code have one guess each time they join, and all of them together about one per second, after 40 at
  once. That is still up to 86,400 a day, so take a password that is no word. Whoever has a realm here or has given the right one since the
  server started is let in without waiting. If the log says that somebody is trying many passwords, renew the code.
- The code stays good when the Lilypad server restarts, and however long yours is online.
- Do not publish logs made with `RUST_LOG=debug`: the code can be worked out from them. `hm_server=debug` alone does not add anything like
  that, but the code itself is in every log.
- Players and server learn each other's IP addresses, those in their local networks included, unless one of them
  [hides them](#hiding-ip-addresses).
- The server asks your router to open a port by itself (UPnP), if the router allows that. It helps players to connect directly, and is
  not needed. To prevent it, turn UPnP off in the router.
- Players must have the same Lilypad server as yours. If you have set another one than that of the released game, they have to start the game
  with the variable `LILYPAD_SERVER` as well.
- The program `lilypad host` is no replacement for this option. It passes players on to the ordinary port, where they all seem to
  come from your own computer.

Players who come with a code are recognised by a key of their own that they prove they have, and which belongs to your world and not
to its address. So they find their realm again even when the code has changed. But **who comes with a code and who comes to an address
are two different people for the server**, even if it is the same game on the same computer. Tell your players to keep to one way.

A solo world that is hosted online from the menu gets another code each time, and friends still find their realms in it.

### Hiding IP addresses

With `--hide-addresses`, or `HEARTHMOOR_HIDE_ADDRESSES=true`, everything between the server and players with the code goes through the
Lilypad server. Neither side learns the address of the other, and nobody's router is asked for a port. Players need not choose
anything: their games do the same by themselves and say "This host hides everyone's IP address." It is slower, and when the Lilypad
server is away for more than a few seconds, everybody who came with the code loses the connection.

- The Lilypad server sees all addresses in any case. Players who come to the ordinary port show theirs to your server as always, and
  know yours.
- Without the option, a player can still hide their own address when they join.
- The Lilypad server has to have version 0.1.5 or a newer one. With an older one nobody gets in with the code, and the log says so:
  "The online server needs an update before it can hide everyone's IP address". Without the option it works.
- Players whose game is older than this are not let in with the code, and are told to update.

### Removing somebody, and a new code

Start the program again with the same `--save` and one of these. It asks the server that is running and ends:

```sh
hearthmoor-server --save saves/world.hearth --guests              # the code, and who has joined with it
hearthmoor-server --save saves/world.hearth --remove-guest Bob    # by name, or by the number that --guests shows
hearthmoor-server --save saves/world.hearth --new-code
```

In the container the save is known already:

```sh
docker compose exec hearthmoor hearthmoor-server --guests
```

- `--remove-guest` ends the seat of that player at once, and their part in a throne they shared. A realm they ruled alone goes to the
  computer. The server does not let their game in again until it is restarted. The code stays the same.
- Whoever has left stays on the list for ten minutes, marked "has left", and can be removed all the same. If two go by the same name, use
  the number.
- Somebody who means it can come back as a new person, with a new key and without their old realm. Then renew the code.
- `--new-code` gives you another code and makes the old one worthless for good. Everybody who came with it has to leave and needs the new
  one, but finds their realm again. The old key is kept as `world.hearth.lilypad.key.old`.
- Only somebody who can read the file `world.hearth.control` beside the save can do any of this. It is there while the server runs.

## Players and addresses

Each player's game has a secret that proves who they are. It is different for every server address, so nobody who runs a
server can use it to pose as one of their players elsewhere. This also means that a server reached through another address
(host name instead of IP, another port, `wss://` instead of `ws://`) takes a returning player for a stranger. Give everyone
one address and keep it.

Upgrading: older versions sent the same secret to every server. Players who update their game are therefore new to servers
they played on before, and start afresh there. Solo worlds are not affected.

## When the world fills up

A world holds up to 16 living realms. Once there is no room for another, newcomers are given an AI realm, and when none of
those is left either they can ask a ruler to share theirs.

A realm whose player leaves is kept by a steward. If no human has ruled it for `--abandon-after` days, it becomes an AI realm
that anyone may take over. Its old ruler can still walk back in until somebody does; after that they start afresh. Time the
server spends switched off counts too, so raise the setting before a long break.

## Saves and backups

Saves are written to a temporary file and then swapped in, so a crash or power cut cannot leave half a save.
The previous three are kept as `world.hearth.bak1` (newest) to `.bak3`. They are only autosave intervals apart, so copy the
file elsewhere now and then; that is safe at any time.

If a save is damaged or comes from an incompatible version, the server refuses to start and leaves the file alone.
To go back, stop the server and copy a backup over `world.hearth`.

Saves contain who ruled what, identified by a hash of each player's secret, never the secret itself. Of players who come with a code
it is a hash of their key. The number by which they recognise the world is in the save too, so a copy of it is the same world to them.

## Monitoring

`GET /healthz` on the same port:

```json
{"status":"ok","players":3,"max_players":32,"year":12,"version":"0.2.1","protocol":11,"ticks":52144,"tick_avg_ms":0.412}
```

`hearthmoor-server --healthcheck` asks the server on this machine and exits with an error if it does not answer.
The container health check uses it.
