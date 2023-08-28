
output "machine1_ip" {
	value = format("ssh -i /Users/jpdionne/.ssh/spacialfix.pem ec2-user@%s", resource.aws_instance.machine1.public_ip)
}
