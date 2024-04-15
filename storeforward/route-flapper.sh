#!/bin/bash


while true; do 
	ip -6 route add unreachable fc00:1::3
       	echo "route inactive"
	sleep 10 
	ip -6 route del unreachable fc00:1::3 
	echo "route active" 
	sleep 10
done
