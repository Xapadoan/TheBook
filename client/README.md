# The Book - Client

## Features

On your first connection, the client will ask a name for you. That's the only auth we do here.
Once you gave yourself a name, the server will automatically generate 8 warriors for you.

## Local setup

Make sure to delete `local/session.txt` if you are setting up or you might end-up
with an old user the server does not recognize.

## Running

Start the client with `cargo run .`