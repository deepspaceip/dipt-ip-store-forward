#include <arpa/inet.h>
#include <assert.h>
#include <errno.h>
#include <linux/if.h>
#include <linux/if_tun.h>
#include <linux/if_ether.h>
#include <linux/icmpv6.h>
#include <linux/ipv6.h>
#include <linux/in6.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/types.h>
#include <unistd.h>

char *ifname = "store0";

int tun_alloc()
{
    struct ifreq ifr;
    int fd, err;

    if( (fd = open("/dev/net/tun", O_RDWR)) < 0 ) {
       perror("open");
       return -1;
    }

    memset(&ifr, 0, sizeof(ifr));

    ifr.ifr_flags = IFF_TUN | IFF_NO_PI;
    strncpy(ifr.ifr_name, ifname, IFNAMSIZ);

    if( (err = ioctl(fd, TUNSETIFF, (void *) &ifr)) < 0 ){
       perror("ioctl");
       close(fd);
       return err;
    }
    //strcpy(ifname, ifr.ifr_name);
    return fd;
}

uint8_t pkt[1500]; // XXX hardcoded mtu
ssize_t tun_read_pkt(int fd, uint8_t **pkt_ret, struct ipv6hdr **ipv6hdr) {
	ssize_t n;
	struct ipv6hdr *hdr;

	assert(pkt_ret != NULL);
	assert(ipv6hdr != NULL);

	if (((n = read(fd, pkt, sizeof(pkt))) < 0) && errno != EAGAIN) {
		perror( "tun_read_pkt pkt");
		close(fd);
		return 0;
	}
	printf("n %d\n", n);
	if (n < sizeof(struct ipv6hdr)) {
		printf("Skipping pkt too small for ipv6hdr");
		return 0;
	}

	if (n < sizeof(struct ipv6hdr)) {
		printf("Skipping pkt too small for ipv6hdr");
		return 0;
	}

	*ipv6hdr = (struct ipv6hdr *)pkt;
	if ((*ipv6hdr)->version != 6) {
		printf("Skipping non ipv6 pkt");
		return 0;
	}

	if (n != (sizeof(struct ipv6hdr) + ntohs((*ipv6hdr)->payload_len))) {
		printf("Skipping packet with wrong payload size");
		return 0;
	}

	*pkt_ret = pkt;
	return n;
}

ssize_t tun_write_pkt(int fd, uint8_t *pkt, ssize_t n) {
	return write(fd, pkt, n);
}

struct ipv6hdr *ipv6hdr(void *pkt, int len) {
	assert(pkt != NULL);
	if (len < sizeof(struct ipv6hdr)) {
		return NULL;
	}
	return (struct ipv6hdr*)pkt;
}

int pkt_len(void *pkt, int len) {
	assert(pkt != NULL);
	if (len < sizeof(struct ipv6hdr)) {
		return len;
	}
	return sizeof(struct ipv6hdr) + ntohs(((struct ipv6hdr*)pkt)->payload_len);
}

struct icmp6hdr *icmp6hdr(void *pkt, int len) {
	struct ipv6hdr *hdr = ipv6hdr(pkt, len);
	assert(hdr != NULL);

	struct icmp6hdr* icmp6hdr = ((void*)pkt + sizeof(struct ipv6hdr));
	len -= sizeof(struct ipv6hdr);
	if (len < sizeof(struct icmp6hdr)) {
		return NULL;
	}
	return icmp6hdr;
}

int raw_sendto(int fd, void *pkt, int len) {
	struct sockaddr_in6 dst_addr;
	char strbuf[INET6_ADDRSTRLEN];

	struct ipv6hdr *hdr = ipv6hdr(pkt, len);
	if (hdr == NULL) {
		printf("Cannot get ipv6hdr\n");
		return -1;
	}

	bzero(&dst_addr, sizeof(dst_addr));
	dst_addr.sin6_family = AF_INET6;
	dst_addr.sin6_addr.s6_addr32[0] = hdr->daddr.s6_addr32[0];
	dst_addr.sin6_addr.s6_addr32[1] = hdr->daddr.s6_addr32[1];
	dst_addr.sin6_addr.s6_addr32[2] = hdr->daddr.s6_addr32[2];
	dst_addr.sin6_addr.s6_addr32[3] = hdr->daddr.s6_addr32[3];

	inet_ntop(AF_INET6, &dst_addr.sin6_addr, strbuf, sizeof(strbuf));
	printf("sendto-ing len=%d to addr=%s\n", len, strbuf);
	ssize_t n = sendto(fd, pkt, len, 0, (struct sockaddr *)&dst_addr, sizeof(dst_addr));
	if ( n < 0) {
		perror("sendto:");
	}
	if (n != len) {
		return errno;
	}
	return 0;
}
