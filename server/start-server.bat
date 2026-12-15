@echo off
setlocal
cd /d "%~dp0\.."
if not exist server\classes mkdir server\classes
javac -encoding UTF-8 -d server\classes List.java Queue.java Stack.java Tier.java Pflegestation.java server\EinfachesJson.java server\PflegestationServer.java
if errorlevel 1 exit /b 1
java -cp server\classes PflegestationServer
