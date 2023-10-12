#!/bin/sh -x
sysctl -w net.ipv6.conf.all.disable_ipv6=0
sysctl -w net.ipv6.conf.default.disable_ipv6=0
sysctl -w net.ipv6.conf.all.forwarding=1
sysctl -w net.ipv6.conf.default.forwarding=1
sysctl -a | egrep net.ipv6.conf.*.keep_addr_on_down | cut -d= -f1 | while read i;do sysctl -w $i=1; done

go run main.go &

ip link show dev persist0
while [ $? != 0 ]; do
	sleep 1
	ip link show dev store0
done
ip addr add fc00:2::1/64 dev store0
ip link set up dev store0


# Incoming packet from hostA into store0
ip -6 rule add from fc00::/64 table 1
ip -6 route add default dev store0 table 1

# Outgoing store0 packets to main table
ip -6 rule add iif store0 table main
ip -6 route add unreachable default

sleep infinity
#ping6 -I store0 fc00:2::1
