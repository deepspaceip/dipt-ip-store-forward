#!/bin/sh -x
sysctl -w net.ipv6.conf.all.disable_ipv6=0

go run main.go &

ip link show dev persist0
while [ $? != 0 ]; do
	sleep 1
	ip link show dev store0
done
ip addr add fc00:1::2/64 dev store0
ip link set up dev store0
ping6 -v -I store0 fc00:1::4
