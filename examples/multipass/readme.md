# Setup

### Network interfaces

Multipass does not manage network interfaces, so we need to create them ourselves. On Windows this
can be done through `network-setup/create-interfaces.ps1`. If you are not using Windows, you can
read the file for inspiration, modify it to suit your needs (hint: an LLM would probably help there)
and submit a patch containing the resulting script so nobody else has to go through the same pain in
the future :)

### Multipass VMs

Assuming the network interfaces have been created, launching the multipass VMs is as easy as running
the following commands:

```bash
multipass launch --name hostA --network name=STOREFWD-AB,mac=02:00:00:00:00:a1,mode=manual --cloud-init init/a.yaml
multipass launch --name hostB --network name=STOREFWD-AB,mac=02:00:00:00:00:b1,mode=manual --network name=STOREFWD-BC,mac=02:00:00:00:00:b2,mode=manual --cloud-init init/b.yaml
multipass launch --name hostC --network name=STOREFWD-BC,mac=02:00:00:00:00:c1,mode=manual --cloud-init init/c.yaml
```

### Store and forward node

Once the VMs are running, we need to copy the `run-storeforward.sh` script to `hostB` and the
`storeforward-rs` Rust binary (make sure to use the latest build _and_ to target linux when
compiling):

```bash
multipass transfer run-storeforward.sh hostB:/home/ubuntu
multipass transfer ../../target/release/storeforward-rs hostB:/home/ubuntu
```

# Run

### Store and forward

With everything set up, we can now run the store-and-forward code:

```bash
multipass exec hostB bash
sudo chmod +x run-storeforward.sh
sudo chmod +x storeforward-rs
sudo ./run-storeforward.sh
```

If you see an error message saying `Device or resource busy`, you might have to delete a leftover
tunnel from a previous run:

```bash
sudo ip link delete storeAndFwd
```

### Verify

Send repeated pings from host A:

```bash
multipass exec hostA -- ping -i 1 -w 20 172.21.0.2
```

Bring the ifC interface down and up in host B:

```bash
multipass exec hostB bash
sudo ip link set ifC down
sleep 3
sudo ip link set ifC up
```

Since pings are configured with a timeout of 20 seconds, and the link will go up after 3 seconds, no
pings should get lost.
