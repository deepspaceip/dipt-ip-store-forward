#!/bin/bash -xe

multipass authenticate
multipass set local.driver=lxd

ip link add jpAB type bridge || true
ip link set up jpAB
ip link add jpBC type bridge || true
ip link set up jpBC

multipass delete -p jpA || true
multipass delete -p jpB || true
multipass delete -p jpC || true

multipass launch --m 1G -n jpA \
	--network name=jpAB,mac=02:00:00:00:00:A1,mode=manual \
	--cloud-init A.yaml
multipass launch --m 1G -n jpB \
	--network name=jpAB,mac=02:00:00:00:00:B1,mode=manual \
	--network name=jpBC,mac=02:00:00:00:00:B2,mode=manual \
	--cloud-init B.yaml
multipass launch --m 1G -n jpC \
	--network name=jpBC,mac=02:00:00:00:00:C1,mode=manual \
	--cloud-init C.yaml

