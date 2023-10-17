package main

/*
#include "tun.c"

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

func consume(fd int, ch chan []byte) {
	for {
		pkt := <- ch
		err := C.raw_sendto(C.int(fd), unsafe.Pointer(&pkt[0]), C.int(len(pkt)))
		if err != 0 {
			errno := syscall.Errno(err)
			switch errno {
				case syscall.EHOSTUNREACH:
					fmt.Printf("Sendto EHOSTUNREACH. Packet dropped\n")
				default:
					fmt.Printf("Sendto errno=%s\n", errno.Error())
			}
		} else {
			fmt.Printf("sendto len=%d\n", len(pkt))
		}
	}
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

	rawfd, _ := syscall.Socket(syscall.AF_INET6, syscall.SOCK_RAW, syscall.IPPROTO_RAW)
	if rawfd < 0 {
		fmt.Println("Raw socket creation failed")
		os.Exit(1)
	}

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

	store_chan := make(chan []byte)
	go consume(rawfd, store_chan)

	for {
		nevents, e := syscall.EpollWait(epfd, events[:], -1)
		if e != nil {
			fmt.Println("epoll_wait: ", e)
			if (e == syscall.EINTR) {
				continue;
			} else {
				break
			}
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

				// Just re-emit the packet as-is with decremented hop_limit
				if ipv6hdr.hop_limit == 0 {
					continue;
				}
				ipv6hdr.hop_limit--

				pkt_slice := C.GoBytes(unsafe.Pointer(pkt), C.int(n))
				store_chan <- pkt_slice
			}
		}
	}
}

