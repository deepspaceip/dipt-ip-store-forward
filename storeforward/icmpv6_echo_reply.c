typedef union {
	char        c[2];
	u_short     s;
} short_union_t;

typedef union {
	u_short     s[2];
	long        l;
} long_union_t;

static __inline__ void
reduce(int * sum)
{
	long_union_t l_util;

	l_util.l = *sum;
	*sum = l_util.s[0] + l_util.s[1];
	if (*sum > 65535) {
		*sum -= 65535;
	}
	return;
}

#include <stdio.h>

unsigned short
in_cksum(void * pkt, int len)
{
	u_short * w;
	int sum = 0;

	w = (u_short *)pkt;
	while ((len -= 32) >= 0) {
		sum += w[0]; sum += w[1];
		sum += w[2]; sum += w[3];
		sum += w[4]; sum += w[5];
		sum += w[6]; sum += w[7];
		sum += w[8]; sum += w[9];
		sum += w[10]; sum += w[11];
		sum += w[12]; sum += w[13];
		sum += w[14]; sum += w[15];
		w += 16;
	}
	len += 32;
	while ((len -= 8) >= 0) {
		sum += w[0]; sum += w[1];
		sum += w[2]; sum += w[3];
		w += 4;
	}
	len += 8;
	if (len) {
		reduce(&sum);
		while ((len -= 2) >= 0) {
			sum += *w++;
		}
	}
	if (len == -1) { /* odd-length packet */
		short_union_t s_util;

		s_util.s = 0;
		s_util.c[0] = *((char *)w);
		s_util.c[1] = 0;
		sum += s_util.s;
	}
	reduce(&sum);
	return sum;
	//return ~sum & 0xffff;
}

uint16_t csum_ipv6_magic(const struct in6_addr *saddr,
			const struct in6_addr *daddr,
			uint32_t len, uint8_t proto, uint16_t csum)
{
	int carry;
	uint32_t ulen;
	uint32_t uproto;
	uint32_t sum = (uint32_t)csum;

	sum += (uint32_t)saddr->s6_addr32[0];
	carry = (sum < (uint32_t)saddr->s6_addr32[0]);
	sum += carry;

	sum += (uint32_t)saddr->s6_addr32[1];
	carry = (sum < (uint32_t)saddr->s6_addr32[1]);
	sum += carry;

	sum += (uint32_t)saddr->s6_addr32[2];
	carry = (sum < (uint32_t)saddr->s6_addr32[2]);
	sum += carry;

	sum += (uint32_t)saddr->s6_addr32[3];
	carry = (sum < (uint32_t)saddr->s6_addr32[3]);
	sum += carry;

	sum += (uint32_t)daddr->s6_addr32[0];
	carry = (sum < (uint32_t)daddr->s6_addr32[0]);
	sum += carry;

	sum += (uint32_t)daddr->s6_addr32[1];
	carry = (sum < (uint32_t)daddr->s6_addr32[1]);
	sum += carry;

	sum += (uint32_t)daddr->s6_addr32[2];
	carry = (sum < (uint32_t)daddr->s6_addr32[2]);
	sum += carry;

	sum += (uint32_t)daddr->s6_addr32[3];
	carry = (sum < (uint32_t)daddr->s6_addr32[3]);
	sum += carry;

	ulen = (uint32_t)htonl((__u32) len);
	sum += ulen;
	carry = (sum < ulen);
	sum += carry;

	uproto = (uint32_t)htonl(proto);
	sum += uproto;
	carry = (sum < uproto);
	sum += carry;

	sum += (sum >> 16) | (sum << 16);
	sum >>= 16;
	return (uint16_t) ~sum;
}

int icmpv6_echo_reply(void *pkt, int len) {
	struct ipv6hdr *hdr = ipv6hdr(pkt, len);
	assert(hdr != NULL);

	struct icmp6hdr* icmp6hdr = ((void*)pkt + sizeof(struct ipv6hdr));
	len -= sizeof(struct ipv6hdr);
	if (len < sizeof(struct icmp6hdr)) {
		return 0;
	}

	struct in6_addr tmpAddr;
	memcpy(&tmpAddr, &hdr->addrs.saddr, sizeof(struct in6_addr));
	memcpy(&hdr->addrs.saddr, &hdr->addrs.daddr, sizeof(struct in6_addr));
	memcpy(&hdr->addrs.daddr, &tmpAddr, sizeof(struct in6_addr));

	icmp6hdr->icmp6_type = 129;

	// checksum
	uint32_t payload_len = ntohs(hdr->payload_len);
	icmp6hdr->icmp6_cksum = 0;
	uint16_t tmp_sum = in_cksum((void *)icmp6hdr, payload_len); 
	icmp6hdr->icmp6_cksum = csum_ipv6_magic(&hdr->addrs.saddr, &hdr->addrs.daddr, payload_len, IPPROTO_ICMPV6, tmp_sum);
	return 1;
}

