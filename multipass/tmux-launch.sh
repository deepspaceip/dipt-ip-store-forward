#!/bin/bash -x

SESSION="multipass-launch"
SESSIONEXISTS=$(tmux list-sessions | grep $SESSION)

if [ "$SESSIONEXISTS" = "" ]
then
    tmux new-session -d -s $SESSION
    tmux send-keys -t 0 './launch.sh' C-m
fi

# Attach Session, on the Main window
tmux attach-session -t $SESSION:0
