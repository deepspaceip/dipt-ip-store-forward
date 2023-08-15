from scapy.layers.tuntap import TunTapInterface
t = TunTapInterface('store0', mode_tun=True)

while True:
    (cls, data, _) = t.recv_raw()
    sys.stdout.write(str(len(data)) + ' ')
    sys.stdout.flush()

