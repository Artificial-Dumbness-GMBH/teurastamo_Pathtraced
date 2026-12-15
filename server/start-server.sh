#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p server/classes
javac -encoding UTF-8 -d server/classes \
  List.java Queue.java Stack.java Tier.java Pflegestation.java \
  server/EinfachesJson.java server/PflegestationServer.java
java -cp server/classes PflegestationServer
