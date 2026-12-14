#!/bin/sh

rm -f server/sessions/*
rm -rf server/data/replays
rm -f client/local/session.txt
echo "Will reset database by dropping it, enter mysql root password"
mysql -u root -p -e 'DROP DATABASE the_book; CREATE DATABASE the_book;'
cd server && cargo sqlx migrate run && cd ..