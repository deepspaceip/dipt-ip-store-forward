# Simulation storeforwarding

## Création des vm

- copier coller les commandes du scripts launch.sh

Une fois les vm démarrée, la topologie réseau sera fonctionnelle et avec les caractéristiques suivantes:

- A <-> B <-> C
- tc qdisc netem de 10Mbit
- B: délai de 30 secondes dans chaque direction, pacing de 10ms

Pour valider:

```
# multipass shell jpA
## ping -v -l3 -W 1000000 -w 10000000 jpC
```

Log de storeforward
```
# tail -f /home/storeforward/storeforward.*
```

## Route flapping

```
# multipass shell jpB
## sudo ./route-flapper.sh
```
Note: si on arrête le service de storeforwarding, la route directe sera encore disponible. 


## tcpdump sur toutes les interfaces

$ ./tmux-tcpdumps
