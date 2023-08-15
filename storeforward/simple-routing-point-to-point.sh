#Single machine 3 "hosts routing" using linux namespaces and bridges:
#
#A <-> B <-> C
#
#space0:
#ifA: fc00::1/64
#ifB: fc00::2/64
#
#space1:
#ifB: fc00:1::2/64
#ifC: fc00:1::3/64
#

# Create namespaces.   One for each "host" and one for each medium (no bridge or neigboor discovery)
ip netns add space0
ip netns add space1
ip netns add A
ip netns add B
ip netns add C

# Create veth pairs, host A
ip link add ifA netns A type veth peer ifAspace0 netns space0
ip netns exec space0 ip link set dev ifAspace0 master space0
ip netns exec A ip addr add fc00::1/64 dev ifA
ip netns exec A ip link set ifA up
ip netns exec space0 ip link set ifAspace0 up

# Create veth pairs, host B
ip link add ifB1 netns B type veth peer ifB1space0 netns space0
ip netns exec space0 ip -6 route add fc00::/64 dev ifB1space0

ip netns exec B ip addr add fc00::2/64 dev ifB1
ip netns exec B ip link set ifB1 up
ip netns exec space0 ip link set ifB1space0 up

ip link add ifB2 netns B type veth peer ifB2space1 netns space1
ip netns exec space0 ip -6 route add fc00:1::/64 dev ifB2space1
ip netns exec B ip addr add fc00:1::2/64 dev ifB2
ip netns exec B ip link set ifB2 up
ip netns exec space1 ip link set ifB2space1 up

# Create veth pairs, host C
ip link add ifC netns C type veth peer ifCspace1 netns space1
ip netns exec space1 ip link set dev ifCspace1 master space1
ip netns exec B ip addr add fc00:1::2/64 dev ifB2
ip netns exec C ip addr add fc00:1::3/64 dev ifC
ip netns exec C ip link set ifC up
ip netns exec space1 ip link set ifCspace1 up

# Validate local pings
ip netns exec A ping -6 fc00::2
ip netns exec C ping -6 fc00:1::2

# Enable ip forwarding
ip netns exec B sysctl net.ipv6.conf.all.forwarding=1

# Add routes
ip netns exec A route -6 add default gw fc00::2
ip netns exec C route -6 add default gw fc00:1::2

# Validate routed pings
ip netns exec A ping -6 fc00:1::3


