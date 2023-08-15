module "ec2_instance" {
  source  = "terraform-aws-modules/ec2-instance/aws"

  name = "machine1"

  instance_type          = "t2.micro"
  key_name               = "spacialfix"
  monitoring             = false
  vpc_security_group_ids = [ resource.aws_security_group.ssh.id ]
  subnet_id              = module.vpc.public_subnets[0]
  associate_public_ip_address = true

}
