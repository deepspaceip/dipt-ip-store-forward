#!/bin/sh

SESSION="sf-shells"
SESSIONEXISTS=$(tmux list-sessions | grep $SESSION)

if [ "$SESSIONEXISTS" = "" ]
then
    tmux new-session -d -s $SESSION

    tmux rename-window -t 0 'Main'
    tmux send-keys -t 'Main' 'multipass exec jpA -- bash -c "### while true; do ping6 -v -l3 -W 1000000 -w 10000000 fc00:1::3; done"' C-m

    tmux split-window -hf
    tmux send-keys -t 'Main' 'multipass exec jpB --  bash -c "cd storeforward; sudo ./build-run-entrypoint.sh"' C-m

    tmux split-window -hf
    tmux send-keys -t 'Main' 'multipass exec jpB -- bash -c "### cd storeforward; sudo ./route-flapper.sh"' C-m

fi

# Attach Session, on the Main window
tmux attach-session -t $SESSION:0
