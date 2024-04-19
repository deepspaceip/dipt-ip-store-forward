#ifndef _TUN_H_
#define _TUN_H_

#include <linux/ipv6.h>
#include <stdint.h>
#include <sys/types.h>

int tun_alloc(const char *ifname);
ssize_t tun_read_pkt(int fd, uint8_t **pkt_ret, struct ipv6hdr **ipv6hdr);
ssize_t tun_write_pkt(int fd, uint8_t *pkt, ssize_t n);
struct ipv6hdr *ipv6hdr(void *pkt, int len);
int raw_sendto(int fd, void *pkt, int len);
#endif
