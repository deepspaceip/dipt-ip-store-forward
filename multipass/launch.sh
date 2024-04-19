#!/bin/bash -lixe

# XXX this script is being blocked by apparmod.  Copy paste!

multipass set local.passphrase="X"
multipass authenticate "X"
multipass set local.driver=lxd

sudo ip link add jpAB type bridge || true
sudo ip link set up jpAB
sudo ip link add jpBC type bridge || true
sudo ip link set up jpBC

multipass delete -p jpA 
multipass delete -p jpB 
multipass delete -p jpC 

multipass launch --m 2G -n jpA \
	--network name=jpAB,mac=02:00:00:00:00:A1,mode=manual \
	--mount ../quinn-space:/home/ubuntu/quinn-space \
	--cloud-init A.yaml 
multipass launch --m 2G -n jpB \
	--network name=jpAB,mac=02:00:00:00:00:B1,mode=manual \
	--network name=jpBC,mac=02:00:00:00:00:B2,mode=manual \
	--mount ../storeforward:/home/ubuntu/storeforward \
	--cloud-init B.yaml
multipass launch --m 2G -n jpC \
	--network name=jpBC,mac=02:00:00:00:00:C1,mode=manual \
	--mount ../quinn-space:/home/ubuntu/quinn-space \
	--cloud-init C.yaml 

./tmux-simul.sh
