#!/bin/bash -x

multipass authenticate
multipass set local.driver=lxd

sudo ip link add jpAB type bridge || true
sudo ip link set up jpAB
sudo ip link add jpBC type bridge || true
sudo ip link set up jpBC

multipass delete -p jpA 
multipass delete -p jpB 
multipass delete -p jpC 

multipass launch --m 1G -n jpA \
	--network name=jpAB,mac=02:00:00:00:00:A1,mode=manual \
	--cloud-init A.yaml 
multipass launch --m 1G -n jpB \
	--network name=jpAB,mac=02:00:00:00:00:B1,mode=manual \
	--network name=jpBC,mac=02:00:00:00:00:B2,mode=manual \
	--mount ../storeforward:/home/ubuntu/storeforward \
	--cloud-init B.yaml
multipass launch --m 1G -n jpC \
	--network name=jpBC,mac=02:00:00:00:00:C1,mode=manual \
	--cloud-init C.yaml 

