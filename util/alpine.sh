#!/bin/sh

. ./common.sh

MIRROR=http://dl-cdn.alpinelinux.org/alpine/

alp() {
    local VER=$1
    local REPOS=$2

    for REPO in $REPOS; do
        index alpine --sys alpine-$VER --mirror ${MIRROR}v$VER --repo $REPO
    done
}

case "$1" in
    3.0)
        alp 3.0 main
        ;;
    3.1)
        alp 3.1 main
        ;;
    3.2)
        alp 3.2 main
        ;;
    3.3)
        alp 3.3 "main community"
        ;;
    3.4)
        alp 3.4 "main community"
        ;;
    3.5)
        alp 3.5 "main community"
        ;;
    3.6)
        alp 3.6 "main community"
        ;;
    3.7)
        alp 3.7 "main community"
        ;;
    3.8)
        alp 3.8 "main community"
        ;;
    3.9)
        alp 3.9 "main community"
        ;;
    3.10)
        alp 3.10 "main community"
        ;;
    3.11)
        alp 3.11 "main community"
        ;;
    3.12)
        alp 3.12 "main community"
        ;;
    3.13)
        alp 3.13 "main community"
        ;;
    3.14)
        alp 3.14 "main community"
        ;;
    3.15)
        alp 3.15 "main community"
        ;;
    3.16)
        alp 3.16 "main community"
        ;;
    3.17)
        alp 3.17 "main community"
        ;;
    3.18)
        alp 3.18 "main community"
        ;;
    3.19)
        alp 3.19 "main community"
        ;;
    3.20)
        alp 3.20 "main community"
        ;;
    3.21)
        alp 3.21 "main community"
        ;;
    3.22)
        alp 3.22 "main community"
        ;;
    3.23)
        alp 3.23 "main community"
        ;;
    old)
        $0 3.0
        $0 3.1
        $0 3.2
        $0 3.3
        $0 3.4
        $0 3.5
        $0 3.6
        $0 3.7
        $0 3.8
        $0 3.9
        $0 3.10
        $0 3.11
        $0 3.12
        $0 3.13
        $0 3.14
        $0 3.15
        $0 3.16
        $0 3.17
        $0 3.18
        $0 3.19
        ;;
    current)
        $0 3.20 # till 2026-04-01
        $0 3.21 # till 2026-11-01
        $0 3.22 # till 2027-05-01
        $0 3.23 # till 2027-11-01
        ;;
    all)
        $0 old
        $0 current
        ;;
esac
