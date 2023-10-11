#!/bin/bash -xe
docker build -t golang-dev -f Dockerfile.dev . 
docker run --rm --name golang-dev -t -i -v $(pwd):/data --privileged=true golang-dev ./build-run-entrypoint.sh

