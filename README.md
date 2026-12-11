# NOT DEPLOYED YET!

![Relay](card.svg)

This is an snlx.net internal project, meaning it was made to be used
in another one. This one is for
[Punny Pi](https://github.com/snlxnet/PunnyPi)
and acts as well,
its relay server for sending the project to a phone.

The alternative was to use
peerjs or tailcat
but
peerjs is flaky on mobile networks without TURN and tailcat wasm works relatively slow.

With this, you open a WebSocket connection on
`relay.snlx.net/doc`, send a message to replace the body of that doc.
Docs are stored in memory.
When you send a new body, the server relays that to all other active connections.
The doc lives in memory until all connections to it are closed.

