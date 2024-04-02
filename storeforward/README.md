
1. Build the dev container

docker build -t golang-dev -f Dockerfile.dev .

2. Launch
 
```
docker compose up --force-recreate
```

Note: force-recreate might be necessary when changing compose.yml networks config section 

3. Test

Ping from A to C:
```
docker exec -t -i storeforward-hostA-1 ping -6 -c1 fc00:1::3
docker exec -t -i storeforward-hostB-1 ip link set eth1 down
docker exec -t -i storeforward-hostA-1 ping -6 -c5 -W 100000 fc00:1::3 &
sleep 10
docker exec -t -i storeforward-hostB-1 ip link set eth1 up
```
