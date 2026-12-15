# The book - Server

## Features:

The server side has many perks, here is a list:
 - [Running the server](#running-the-server), obviously. You'll need it to connect any client.

### Server side features

Se

## Setup:

**Probably outdated for now, but keeping it as a reminder there is something here I should fix if I want to deploy one day**

```sh
docker compose up -d
docker cp ./seeds the_book_db:/home/seeds
docker exec -it the_book_db /usr/bin/mysql -u <DB_USER> -p -e 'USE <DB_NAME>;SOURCE /home/seeds/<any_file>.sql'
```

## Update

```sh
docker compose build
```

## Local setup:

If you compile on Linux and also target Linux, make sure you install pkg-config (apt install pkg-config).
It is required for OpenSSL to work

Most likely, you are the future me and came back here after a long time not playing / developing at all.
The first thing you will want to do is resetting all things for a clean setup, here is what to do:
 - Connect to your db as root and drop the database, its named `the_book`, or any value the env var `DB_NAME` holds.
 - Create back the db
 - now delete the save files: `rm saves/players/* && rm saves/warriors/*`
 - also delete the server side sessions: `rm sessions/*`
 - run the `cargo sqlx migrate run` command (from the server directory) to create all the tables you need.


## Running the server

After having a correct reset, you can start the server. In local, it's `cargo run . --start-server`

## Code organization and principles.

### Repositories

Repositories are based on a Model, CreateSchema, UpdateSchema. This may evolve to drop the Model and use an entity directly.
A Repository will never open or close a transaction.
