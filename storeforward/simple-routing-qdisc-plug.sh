#Single machine 3 "hosts routing" using linux namespaces and bridges:
#
#A <-> B <-> C
#
#br0 (Long delay medium):
#ifA: fc00::1/64
#ifB: fc00::2/64
#
#br1:
#ifB: fc00:1::2/64
#ifC: fc00:1::3/64
#

# Create namespaces.   One for each "host" and one for each "medium/bridge"
ip netns add br0
ip netns add br1
ip netns add A
ip netns add B
ip netns add C

# Create one bridge per medium namespace
ip netns exec br0 ip link add dev br0 type bridge
ip netns exec br1 ip link add dev br1 type bridge
ip netns exec br0 ip link set br0 up
ip netns exec br1 ip link set br1 up

# Create veth pairs, host A
ip link add ifA netns A type veth peer ifAbr0 netns br0
A_MAC=$(ip netns exec A cat /sys/class/net/ifA/address)
ip netns exec br0 ip link set dev ifAbr0 master br0
ip netns exec A ip addr add fc00::1/64 dev ifA
ip netns exec A ip link set ifA up
ip netns exec br0 ip link set ifAbr0 up

# Create veth pairs, host B
ip link add ifB1 netns B type veth peer ifB1br0 netns br0
B1_MAC=$(ip netns exec B cat /sys/class/net/ifB1/address)
ip netns exec br0 ip link set dev ifB1br0 master br0
ip netns exec B ip addr add fc00::2/64 dev ifB1
ip netns exec B ip link set ifB1 up
ip netns exec br0 ip link set ifB1br0 up

ip link add ifB2 netns B type veth peer ifB2br1 netns br1
ip netns exec br1 ip link set dev ifB2br1 master br1
ip netns exec B ip addr add fc00:1::2/64 dev ifB2
ip netns exec B ip link set ifB2 up
ip netns exec br1 ip link set ifB2br1 up

# Create veth pairs, host C
ip link add ifC netns C type veth peer ifCbr1 netns br1
ip netns exec br1 ip link set dev ifCbr1 master br1
ip netns exec C ip addr add fc00:1::3/64 dev ifC
ip netns exec C ip link set ifC up
ip netns exec br1 ip link set ifCbr1 up

# Validate local pings
ip netns exec A ping -6 -c1 fc00::2
ip netns exec C ping -6 -c1 fc00:1::2

# Enable ip forwarding
ip netns exec B sysctl net.ipv6.conf.all.forwarding=1

# Add routes and static neighboors
ip netns exec A route -6 add default gw fc00::2
ip netns exec C route -6 add default gw fc00:1::2

ip netns exec A ip neigh add fc00::2 dev ifA lladdr $B1_MAC router
ip netns exec B ip neigh add fc00::1 dev ifB1 lladdr $A_MAC

# Validate routed pings
ip netns exec A ping -6 -c1 fc00:1::3

# Add netem delays in br0 ns
ip netns exec br0 tc qdisc add dev ifAbr0 root plug
ip netns exec br0 tc qdisc add dev ifB1br0 root plug

# Validate routed pings
ip netns exec A ping -6 -c1 fc00:1::3

# Hold & ping & release packets
ip netns exec br0 tc qdisc change dev ifAbr0 handle 8004 plug block

ip netns exec A ping -6 -c1 fc00:1::3 &
sleep 5
ip netns exec br0 tc qdisc change dev ifAbr0 handle 8004 plug release_indefinite

