
1. Build the dev container

docker build -t golang-dev -f Dockerfile.dev

2. Launch
 
docker compose up --force-recreate

Note: force-recreate might be necessary when changing compose.yml networks config section 

3. Inspect

docker exec -t -i storeforward-hostA-1 /bin/bash
ping6 hostB
ping6 hostC
