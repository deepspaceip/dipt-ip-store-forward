#!/bin/sh -x

# setup netns to protect against multipass networkmanagement
ip netns add storeforward

netns () {
	ip netns exec storeforward "$@"
}

netns sysctl -w net.ipv6.conf.all.disable_ipv6=0
netns sysctl -w net.ipv6.conf.default.disable_ipv6=0
netns sysctl -w net.ipv6.conf.all.forwarding=1
netns sysctl -w net.ipv6.conf.default.forwarding=1
netns sysctl -w net.ipv6.conf.all.ignore_routes_with_linkdown=1
netns sysctl -w net.ipv6.conf.default.ignore_routes_with_linkdown=1
netns sysctl -a | egrep net.ipv6.conf.*.keep_addr_on_down | cut -d= -f1 | while read i;do netns sysctl -w $i=1; done

# lo interface is not up in new namespace!
netns ip link set up lo

# Setup test interfaces
ifB1=$(ip link show |grep -B1 "02:00:00:00:00:b1"|head -1 |cut -d: -f2)
ip link set dev $ifB1 down
ip link set dev $ifB1 name ifB1
ip link set dev ifB1 netns storeforward
netns ip addr add fc00::2/64 dev ifB1
netns ip link set up dev ifB1

ifB2=$(ip link show |grep -B1 "02:00:00:00:00:b2"|head -1 |cut -d: -f2)
ip link set dev $ifB2 down
ip link set dev $ifB2 name ifB2
ip link set dev ifB2 netns storeforward
netns ip addr add fc00:1::2/64 dev ifB2 #noprefixroute
netns ip link set up dev ifB2

# Add permanent neighbours
ip neigh add fc00::3 dev ifB1 lladdr 02:00:00:00:00:a1 #host A
ip neigh add fc00:1::3 dev ifB2 lladdr 02:00:00:00:00:c1 #host C

# Build and run storeforward 
CGO_ENABLED=1 go build main.go
# XXX need to mount cgroup to avoid go internal error
netns bash -c "mount -t cgroup2 cgroup2 /sys/fs/cgroup; mount -t securityfs securityfs /sys/kernel/security/; CGO_ENABLED=1 go run main.go"  &
#netns bash -c "mount -t cgroup2 cgroup2 /sys/fs/cgroup; mount -t securityfs securityfs /sys/kernel/security/; CGO_ENABLED=1 strace -f go run main.go 2>&1 |grep sendto"  &

# Wait for interface to come up
netns ip link show dev store0
while [ $? != 0 ]; do
	sleep 1
	netns ip link show dev store0
done
netns ip addr add fc00:2::1/64 dev store0
netns ip link set up dev store0

# Incoming packet from hostA into store0
netns ip -6 rule add iif ifB1 table 1
netns ip -6 route add default dev store0 table 1

# Outgoing store0 packets to main table
# netns ip -6 rule add iif store0 table main
# Use a pair or host route . One direct and one "unreachable" so EHOSTUNREACH is emitted.
# Ideally i'd link to find an equivalent with prefix routes.
# XXX netns ip -6 route add unreachable fc00:1::/64
# netns ip -6 route add fc00:1::3 dev ifB2 metric 256 protocol static
# netns ip -6 route add unreachable fc00:1::3 metric 500 protocol static

sleep infinity
#ping6 -I store0 fc00:2::1
