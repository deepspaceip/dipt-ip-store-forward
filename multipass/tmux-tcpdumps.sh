#!/bin/sh

SESSION="sf-tcpdumps"
SESSIONEXISTS=$(tmux list-sessions | grep $SESSION)

if [ "$SESSIONEXISTS" = "" ]
then
    tmux new-session -d -s $SESSION

    tmux rename-window -t 0 'Main'
    tmux send-keys -t 'Main' 'multipass exec jpA -- sudo tcpdump -i ifA' C-m

    tmux split-window -vf
    tmux send-keys -t 'Main' 'multipass exec jpB -- sudo tcpdump -i ifB1 & multipass exec jpB -- sudo tcpdump -i ifB2' C-m

    tmux split-window -vf
    tmux send-keys -t 'Main' 'multipass exec jpC -- sudo tcpdump -i ifC' C-m
fi

# Attach Session, on the Main window
tmux attach-session -t $SESSION:0
