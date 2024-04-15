package main

// #include "tun.c"
import "C"

import (
	"fmt"
	"os"
	"syscall"
	"time"
	"unsafe"
)

const (
	MaxEpollEvents = 32
)

func forward(fd int, fwd_chan chan []byte, store_chan chan []byte) {
	for {
		pkt := <- fwd_chan
		err := C.raw_sendto(C.int(fd), unsafe.Pointer(&pkt[0]), C.int(len(pkt)))
		if err != 0 {
			switch errno := syscall.Errno(err); errno {
				case syscall.EHOSTUNREACH:
					fmt.Printf("Forwarding: Sendto EHOSTUNREACH. Store packet.\n")
					store_chan <- pkt
					continue
				case syscall.ENETUNREACH:
					fmt.Printf("Forwarding: Sendto ENETUNREACH. Store packet.\n")
					store_chan <- pkt
					continue
				default:
					fmt.Printf("Forwarding: unexpected sendto errno=%s\n", errno.Error())
					os.Exit(1)
			}
		} else {
			fmt.Printf("Forwarding: sendto len=%d\n", len(pkt))
		}
	}
}

func destore(fd int, store_chan chan []byte) {
	for {
		//fmt.Printf("Destoring... (channel length=%d)\n", len(store_chan))
		pkt := <- store_chan
		try_cnt := 0
		for {
			err := C.raw_sendto(C.int(fd), unsafe.Pointer(&pkt[0]), C.int(len(pkt)))
			if err == 0 {
				fmt.Printf("Destoring: success (channel length:=%d, try_cnt=%d)\n", len(store_chan), try_cnt)
				break
			}
			switch errno := syscall.Errno(err); errno {
				case syscall.EHOSTUNREACH:
					fmt.Printf("Destoring: EHOSTUNREACH (channel length=%d, try_cnt=%d)\n", len(store_chan), try_cnt)
					try_cnt = try_cnt + 1
					// XXX Wait and retry.  We could react to netlink event or other signal instead
					time.Sleep(1 * time.Second)
				case syscall.ENETUNREACH:
					fmt.Printf("Destoring: ENETUNREACH (channel length=%d, try_cnt=%d)\n", len(store_chan), try_cnt)
					try_cnt = try_cnt + 1
					// XXX Wait and retry.  We could react to netlink event or other signal instead
					time.Sleep(1 * time.Second)
				default:
					fmt.Printf("Destoring: unexpected sendto errno=%s\n", errno.Error())
					os.Exit(1)
			}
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

	fwd_fd, _ := syscall.Socket(syscall.AF_INET6, syscall.SOCK_RAW, syscall.IPPROTO_RAW)
	if fwd_fd < 0 {
		fmt.Println("Raw socket creation failed")
		os.Exit(1)
	}
	destore_fd, _ := syscall.Socket(syscall.AF_INET6, syscall.SOCK_RAW, syscall.IPPROTO_RAW)
	if destore_fd < 0 {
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

	fwd_chan := make(chan []byte, 10000)
	store_chan := make(chan []byte, 10000)
	go forward(fwd_fd, fwd_chan, store_chan)
	go destore(destore_fd, store_chan)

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

//				fmt.Printf("pkt len: %d\n", n)
//				fmt.Printf("payload len: %d\n", C.ntohs(ipv6hdr.payload_len))
//				dumppkt := (*[1 << 30]byte)(unsafe.Pointer(pkt))[:n:n]
//				fmt.Printf("Pkt: %s\n", hex.Dump(dumppkt))

				// Just re-emit the packet as-is with decremented hop_limit
				if ipv6hdr.hop_limit == 0 {
					continue;
				}
				ipv6hdr.hop_limit--

				pkt_slice := C.GoBytes(unsafe.Pointer(pkt), C.int(n))
				fwd_chan <- pkt_slice
			}
		}
	}
}

