# quickEncrypt
No nonsense self-hosted (soon to be) end to end encrypted messaging 

## Usage
This project currently contains two main crates: the client and the server. The server's role is that of a relay. Clients can register with the server, and send messages to other registered clients through the server. 

The server currently takes no input. It is hardcoded to run on ws://localhost:8001. The client can currently interact with the server like this

Client 1
```text
register as bob at ws://localhost:8001
```

Client 2
```text
register as alice at ws://localhost:8001
send thisisthemessage to bob as alice ws://localhost:8001
```

And bob (client 1) will recieve the message, and its sender's username, routing the message through the server. Note the language of "using," as the server is just a relay for messages, not a place for them to be stored. There is currently no authentication.

## Project Layout
