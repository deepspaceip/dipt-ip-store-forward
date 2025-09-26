#!/bin/sh -x

# Enable IPv4 and IPv6 forwarding
sysctl -w net.ipv4.ip_forward=1
sysctl -w net.ipv4.conf.all.forwarding=1
sysctl -w net.ipv4.conf.default.forwarding=1
sysctl -w net.ipv4.conf.all.ignore_routes_with_linkdown=1
sysctl -w net.ipv4.conf.default.ignore_routes_with_linkdown=1
sysctl -w net.ipv6.conf.all.disable_ipv6=0
sysctl -w net.ipv6.conf.default.disable_ipv6=0
sysctl -w net.ipv6.conf.all.forwarding=1
sysctl -w net.ipv6.conf.default.forwarding=1
sysctl -w net.ipv6.conf.all.ignore_routes_with_linkdown=1
sysctl -w net.ipv6.conf.default.ignore_routes_with_linkdown=1
sysctl -a | egrep net.ipv6.conf.*.keep_addr_on_down | cut -d= -f1 | while read i;do sysctl -w $i=1; done

# Add permanent neighbours
ip neigh add 172.20.0.3 dev ifA lladdr 02:00:00:00:00:a1 #host A
ip neigh add fc00::3 dev ifA lladdr 02:00:00:00:00:a1 #host A
ip neigh add 172.21.0.3 dev ifC lladdr 02:00:00:00:00:c1 #host C
ip neigh add fc00:1::3 dev ifC lladdr 02:00:00:00:00:c1 #host C

# Run the store and forward tunnel interface
./storeforward-rs storeAndFwd &

# Wait for the store and forward interface to come up
sleep 2
ip link set up dev storeAndFwd

# Incoming packets from hostA and hostB into storeAndFwd
ip rule add iif ifA table 1
ip rule add iif ifC table 1
ip route add default dev storeAndFwd table 1
ip -6 rule add iif ifA table 1
ip -6 rule add iif ifC table 1
ip -6 route add default dev storeAndFwd table 1

# Ensure outgoing packets to hosts are never sent through eth0
ip route add unreachable 172.20.0.0/24 metric 50
ip route add unreachable 172.21.0.0/24 metric 50

sleep infinity
