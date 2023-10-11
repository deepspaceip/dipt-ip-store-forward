package main

/*
#include "tun.c"
#include "icmpv6_echo_reply.c"

*/
import "C"
import (
	"encoding/hex"
	"fmt"
	"os"
	"syscall"
	"unsafe"
)

const (
	MaxEpollEvents = 32
)


func isIcmpV6Echo(pkt *C.uint8_t, n C.ssize_t) bool {
	ipv6hdr := C.ipv6hdr(unsafe.Pointer(pkt), C.int(n))
	if ipv6hdr == nil {
			return false
	}
	if ipv6hdr.nexthdr != syscall.IPPROTO_ICMPV6 {
		return false
	}
	icmp6hdr := C.icmp6hdr(unsafe.Pointer(pkt), C.int(n))
	if icmp6hdr == nil {
		return false
	}
	if icmp6hdr.icmp6_type != 128 {
		return false
	}

	return true
}

func main() {
	var event syscall.EpollEvent
	var events [MaxEpollEvents]syscall.EpollEvent

	tunfd := int(C.tun_alloc())
	if tunfd < 0 {
		fmt.Println("tun_alloc failed")
		os.Exit(1)
	}
	fmt.Printf("Tun device opened fd=%d\n", tunfd)

	syscall.SetNonblock(tunfd, true)

	epfd, e := syscall.EpollCreate1(0)
	if e != nil {
		fmt.Println("epoll_create1: ", e)
		os.Exit(1)
	}
	defer syscall.Close(epfd)

	event.Events = syscall.EPOLLIN
	event.Fd = int32(tunfd)

	if e = syscall.EpollCtl(epfd, syscall.EPOLL_CTL_ADD, tunfd, &event); e != nil {
		fmt.Println("epoll_ctl: ", e)
		os.Exit(1)
	}
	for {
		nevents, e := syscall.EpollWait(epfd, events[:], -1)
		if e != nil {
			fmt.Println("epoll_wait: ", e)
			break
		}

		for ev := 0; ev < nevents; ev++ {
			if int(events[ev].Fd) == tunfd {
				// Read
				var pkt *C.uint8_t
				var ipv6hdr *C.struct_ipv6hdr
				n := C.tun_read_pkt(C.int(tunfd), &pkt, &ipv6hdr)
				if n == 0 {
					continue
				}

				fmt.Printf("pkt len: %d\n", n)
				fmt.Printf("payload len: %d\n", C.ntohs(ipv6hdr.payload_len))
				dumppkt := (*[1 << 30]byte)(unsafe.Pointer(pkt))[:n:n]
				fmt.Printf("Pkt: %s\n", hex.Dump(dumppkt))

				if (isIcmpV6Echo(pkt, n)) {
					// Convert to echo reply
					fmt.Printf("icmpv6 echo\n");
					C.icmpv6_echo_reply(unsafe.Pointer(pkt), C.int(n))
				} else {
					// Just re-emit the packet as is.
				}
				ipv6hdr.hop_limit--
					
				// Write
				C.tun_write_pkt(C.int(tunfd), pkt, n)
			}
		}
	}
}

