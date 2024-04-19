#!/bin/sh

SESSION="storeforward"
SESSIONEXISTS=$(tmux list-sessions | grep $SESSION)

if [ "$SESSIONEXISTS" = "" ]
then
    tmux new-session -d -s $SESSION

    tmux rename-window -t 0 'Main'
    tmux send-keys -t 'Main' 'multipass shell jpA' C-m

    tmux split-window -hf
    tmux send-keys -t 'Main' 'multipass shell jpB' C-m

    tmux split-window -hf
    tmux send-keys -t 'Main' 'multipass shell jpB' C-m

fi

# Attach Session, on the Main window
tmux attach-session -t $SESSION:0
