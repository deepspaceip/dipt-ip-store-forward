provider "aws" {
	region = "ca-central-1"
}


module "vpc" {
	source = "terraform-aws-modules/vpc/aws"
	name = "spacialfix"
	
	cidr = "10.0.0.0/16"
	azs = ["ca-central-1a"]
	private_subnets = ["10.0.1.0/24"]
	public_subnets = ["10.0.2.0/24"]

	enable_nat_gateway = true
	single_nat_gateway = true
	enable_dns_hostnames = true
}

resource "aws_security_group" "ssh" {
	name = "node ssh access"
 	vpc_id = module.vpc.vpc_id

	ingress {
		from_port = 22
		to_port = 22
		protocol = "tcp"
		cidr_blocks = ["0.0.0.0/0"]
	}

	egress {
		from_port = 0
		to_port = 0
		protocol = "all"
		cidr_blocks = ["0.0.0.0/0"]
	}

}

