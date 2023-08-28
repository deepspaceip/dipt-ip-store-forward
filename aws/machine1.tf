data "aws_ami" "amzn-linux-2023-ami" {
  most_recent = true
  owners      = ["amazon"]

  filter {
    name   = "name"
    values = ["al2023-ami-2023.*-x86_64"]
  }
}

resource "aws_instance" "machine1" {
  ami 			 = data.aws_ami.amzn-linux-2023-ami.id
  instance_type          = "t2.micro"
  key_name               = "spacialfix"
  monitoring             = false
  vpc_security_group_ids = [ resource.aws_security_group.ssh.id ]
  subnet_id              = module.vpc.public_subnets[0]
  associate_public_ip_address = true

  user_data = <<EOF
#!/bin/bash
yum install -y git tcpdump pip iproute-tc
pip install scapy
EOF

  provisioner "local-exec" {
  	environment = {
		URL="ec2-user@${resource.aws_instance.machine1.public_ip}:/home/ec2-user/spacialfix"
	}
  	command = <<EOF
git remote add machine1 $URL || git remote set-url machine1 $URL;
git config --add --local core.sshCommand 'ssh -i ~/.ssh/spacialfix.pem';
git push --set-upstream machine1 main
EOF
  }
}

