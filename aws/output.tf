
output "machine1_ip" {
	value = resource.aws_instance.machine1.public_ip
}
