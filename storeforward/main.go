package main

// #include "tun.h"
import "C"

import (
	"fmt"
	"os"
	"syscall"
	"time"
	"unsafe"
)

const (
	MaxEpollEvents = 32;
	MAX_CHAN_CAP = 1024*1024;
	ARTIFICIAL_FWD_DELAY = 30 * time.Second;
	PACKET_PACE_MS = 10 * time.Millisecond;
)

type timedPacket struct {
	t time.Time;
	data []byte;
}

var ifname string = os.Args[1]
func logln(a ...any) {
	fmt.Println(ifname, a)
}

func logf(format string, a ...any) {
	msg := fmt.Sprintf(format, a...)
	fmt.Printf("%s %s", ifname, msg)
}


func NewTimedPacket(data []byte) *timedPacket {
	pkt := timedPacket{ t: time.Now(), data: data }
	return &pkt
}

func delay(pkt timedPacket, lastSentTime time.Time) time.Time {
	// Artificial delay to replace netem
	outTime := pkt.t.Add(ARTIFICIAL_FWD_DELAY)
	// Do not send faster than what the downstream buffers can handle
	paceTime := lastSentTime.Add(PACKET_PACE_MS)
	time.Sleep(time.Until(outTime))
	time.Sleep(time.Until(paceTime))
	return time.Now()
}

func forward(fd int, fwd_chan chan timedPacket, store_chan chan []byte) {
	max_chan_len := 0
	lastSentTime := time.Now()
	for {
		if (len(fwd_chan) > max_chan_len) {
			max_chan_len = len(fwd_chan)
		}
		if (len(fwd_chan) == MAX_CHAN_CAP) {
			logln("Forwarding: len_fwd_chan==max_chan_len!")
		}
		pkt := <- fwd_chan
		lastSentTime = delay(pkt, lastSentTime);
		err := C.raw_sendto(C.int(fd), unsafe.Pointer(&pkt.data[0]), C.int(len(pkt.data)))
		if err != 0 {
			switch errno := syscall.Errno(err); errno {
				case syscall.EHOSTUNREACH:
					logln("Forwarding: Sendto EHOSTUNREACH. Store packet.")
					store_chan <- pkt.data
					continue
				case syscall.ENETUNREACH:
					logln("Forwarding: Sendto ENETUNREACH. Store packet.")
					store_chan <- pkt.data
					continue
				default:
					logf("Forwarding: unexpected sendto errno=%s\n", errno.Error())
					os.Exit(1)
			}
		} else {
			logf("Forwarding: sendto pkt_len=%d fwd_chan_len=%d max_chan_len=%d\n", len(pkt.data), len(fwd_chan), max_chan_len)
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
				logf("Destoring: success (channel length:=%d, try_cnt=%d)\n", len(store_chan), try_cnt)
				break
			}
			switch errno := syscall.Errno(err); errno {
				case syscall.EHOSTUNREACH:
					logf("Destoring: EHOSTUNREACH (channel length=%d, try_cnt=%d)\n", len(store_chan), try_cnt)
					try_cnt = try_cnt + 1
					// XXX Wait and retry.  We could react to netlink event or other signal instead
					time.Sleep(1 * time.Second)
				case syscall.ENETUNREACH:
					logf("Destoring: ENETUNREACH (channel length=%d, try_cnt=%d)\n", len(store_chan), try_cnt)
					try_cnt = try_cnt + 1
					// XXX Wait and retry.  We could react to netlink event or other signal instead
					time.Sleep(1 * time.Second)
				default:
					logf("Destoring: unexpected sendto errno=%s\n", errno.Error())
					os.Exit(1)
			}
		}
	}
}

func main() {
	var event syscall.EpollEvent
	var events [MaxEpollEvents]syscall.EpollEvent

	tunfd := int(C.tun_alloc(C.CString(ifname)))
	if tunfd < 0 {
		logln("tun_alloc failed")
		os.Exit(1)
	}
	logf("Tun device opened fd=%d\n", tunfd)

	syscall.SetNonblock(tunfd, true)

	fwd_fd, _ := syscall.Socket(syscall.AF_INET6, syscall.SOCK_RAW, syscall.IPPROTO_RAW)
	if fwd_fd < 0 {
		logln("Raw socket creation failed")
		os.Exit(1)
	}
	destore_fd, _ := syscall.Socket(syscall.AF_INET6, syscall.SOCK_RAW, syscall.IPPROTO_RAW)
	if destore_fd < 0 {
		logln("Raw socket creation failed")
		os.Exit(1)
	}


	epfd, e := syscall.EpollCreate1(0)
	if e != nil {
		logln("epoll_create1: ", e)
		os.Exit(1)
	}
	defer syscall.Close(epfd)

	event.Events = syscall.EPOLLIN
	event.Fd = int32(tunfd)

	if e = syscall.EpollCtl(epfd, syscall.EPOLL_CTL_ADD, tunfd, &event); e != nil {
		logln("epoll_ctl: ", e)
		os.Exit(1)
	}


	fwd_chan := make(chan timedPacket, MAX_CHAN_CAP)
	store_chan := make(chan []byte, MAX_CHAN_CAP)
	go forward(fwd_fd, fwd_chan, store_chan)
	go destore(destore_fd, store_chan)

	for {
		nevents, e := syscall.EpollWait(epfd, events[:], -1)
		if e != nil {
			logln("epoll_wait: ", e)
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
				fwd_chan <- *NewTimedPacket(pkt_slice)
			}
		}
	}
}

