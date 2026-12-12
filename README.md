# dipt-ip-store-forward

An IP packet forwarder which stores packets during intermittence, instead of dropping. This is specially useful in deep space scenarios where orbiters have intermittent contacts. See [IETF TIPTOP IP Architecture](https://datatracker.ietf.org/doc/draft-ietf-tiptop-ip-architecture/).

This user-space tool captures packets from a Linux TUN interface and forwards them to their destinations,
storing packets when the network is unreachable and automatically retransmitting them when
connectivity is restored. The configuration of the forwarding node should add a default incoming route to the TUN interface for the tool to work. The process reacts to route changes by listening to netlink events so that when an interface becomes up, it retries to send packets.

### Features

- **Store-and-forward/buffering**: automatically stores packets when destinations are unreachable and
  retransmits them when routes become available
- **Persistent Storage**: stores undeliverable packets to disk, surviving application restarts
- **Dual-stack**: supports both IPv4 and IPv6

### Build

Run `cargo build --release`. The `storeforward` binary will be created under `target/release/storeforward`.

### Usage

```bash
storeforward <tunnel_name>
```

Where `<tunnel_name>` is the name of the TUN interface to create (e.g., `tun0`).

Running the tool does the following:

1. Create a TUN interface named `<tunnel_name>`
2. Start capturing packets from the interface
3. Forward packets to their destinations
4. Store any undeliverable packets in the `stored-packets` directory
5. Monitor for network changes and automatically retry failed deliveries once a route becomes
   available

### Advanced example

See [examples/multipass/readme.md](./examples/multipass/readme.md) for an example spanning multiple
virtual machines.

### Other Implementations

We have been made aware of this in-kernel SRv6 implementation, but we have not tested it: 
[IP-Store-carry-and-forward](https://github.com/KathyNJU/IP-Store-carry-and-forward).

### Acknowledgements

With special thanks to Marc Blanchet ([Viagénie inc.](https://www.viagenie.ca/)) for funding this
work and to [Jean-Philippe Dionne](https://github.com/jpdionne) for creating the first version of
this tool in Go. This project wouldn't have happened without them.

