#Single machine 3 "hosts routing" using linux namespaces and bridges:
#
#A <-space0-> B <-br1-> C
#
#space0 (Long delay medium, no neighboor discovery):
#ifA: fc00::1/64
#ifB: fc00::2/64
#
#br1 (neigboor discovery:
#ifB: fc00:1::2/64
#ifC: fc00:1::3/64
#

# Create namespaces.   One for each "host" and one for each "space"
ip netns add space0
ip netns add br1
ip netns add A
ip netns add B
ip netns add C

# Create veth pairs, host A
ip link add ifA netns A type veth peer ifAspace0 netns space0
A_MAC=$(ip netns exec A cat /sys/class/net/ifA/address)
ip netns exec A ip addr add fc00::1/64 dev ifA
ip netns exec A ip link set ifA up
ip netns exec space0 ip link set ifAspace0 up

# Create veth pairs, host B
ip link add ifB1 netns B type veth peer ifB1space0 netns space0
B1_MAC=$(ip netns exec B cat /sys/class/net/ifB1/address)
ip netns exec B ip addr add fc00::2/64 dev ifB1
ip netns exec B ip link set ifB1 up
ip netns exec space0 ip link set ifB1space0 up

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

# Add static neighboors
ip netns exec A ip neigh add fc00::2 dev ifA lladdr $B1_MAC router
ip netns exec B ip neigh add fc00::1 dev ifB1 lladdr $A_MAC

# Validate local pings
ip netns exec A ping -6 -c1 fc00::2
ip netns exec C ping -6 -c1 fc00:1::2

# Enable ip forwarding and add routes
ip netns exec B sysctl net.ipv6.conf.all.forwarding=1
ip netns exec A route -6 add default gw fc00::2
ip netns exec C route -6 add default gw fc00:1::2

# Validate routed pings
ip netns exec A ping -6 -c1 fc00:1::3

# Add plug delays in space0 ns
ip netns exec space0 tc qdisc add dev ifAspace0 root plug
ip netns exec space0 tc qdisc add dev ifB1space0 root plug

# Validate routed pings
ip netns exec A ping -6 -c1 fc00:1::3

# Hold & ping & release packets
ip netns exec space0 tc qdisc change dev ifAspace0 handle 8004 plug block

ip netns exec A ping -6 -c1 fc00:1::3 &
sleep 5
ip netns exec space0 tc qdisc change dev ifAspace0 handle 8004 plug release_indefinite

