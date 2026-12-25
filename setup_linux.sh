#!/bin/bash

# If there's a problem, exit with error status
set -e

# install libjson-c-dev if not already installed
dpkg --list | grep libjson-c-dev || error_code=$?
if [[ $error_code -ne 0 ]]
then
    sudo apt-get update
    sudo apt-get install -y libjson-c-dev
fi

# download ICU4C binaries if they don't exist
if [[ ! -d gh-cache ]]
then
    mkdir -p gh-cache
fi

# ensure that the Python `enum` module is installed
# Github Actions uses Python 3.10 as of Feb 2024
python3 -c 'import importlib.util, sys
if importlib.util.find_spec("enum"):
    print("The enum module is already installed")
else:
    print("The enum module is not installed yet")
    sys.exit(1)
'
error_code=$?
if [[ $error_code -ne 0 ]]
then
    sudo apt-get install python3-enum34
fi

# Install a Rust version for icu4x
# Get the current version string (e.g., "rustc 1.87.0")
if [[ "$(rustc --version 2>/dev/null)" != *"1.87"* ]]; then
    if command -v rustup &> /dev/null; then
        echo "Updating Rust to 1.87..."
        rustup install 1.87
    else
        echo "Error: rustc is not 1.87 and rustup was not found to perform the update."
        exit 1
    fi
else
    echo "rustc 1.87 is already installed."
fi

function download_71_1() {
  if [[ ! -f icu4c-71_1-Ubuntu20.04-x64.tgz ]]
  then
    wget https://github.com/unicode-org/icu/releases/download/release-71-1/icu4c-71_1-Ubuntu20.04-x64.tgz
  fi
}


function download_72_1() {
  if [[ ! -f icu4c-72_1-Ubuntu22.04-x64.tgz ]]
  then
    wget https://github.com/unicode-org/icu/releases/download/release-72-1/icu4c-72_1-Ubuntu22.04-x64.tgz
  fi
}


function download_73_1() {
  if [[ ! -f icu4c-73_1-Ubuntu22.04-x64.tgz ]]
  then
    wget https://github.com/unicode-org/icu/releases/download/release-73-1/icu4c-73_1-Ubuntu22.04-x64.tgz
  fi
}


function download_74_1() {
  if [[ ! -f icu4c-74_1-Ubuntu22.04-x64.tgz ]]
  then
    wget https://github.com/unicode-org/icu/releases/download/release-74-1/icu4c-74_1-Ubuntu22.04-x64.tgz
  fi
}


function download_74_2() {
  if [[ ! -f icu4c-74_2-Ubuntu22.04-x64.tgz ]]
  then
    wget https://github.com/unicode-org/icu/releases/download/release-74-2/icu4c-74_2-Ubuntu22.04-x64.tgz
  fi
}

function download_75_1() {
  if [[ ! -f icu4c-75_1-Ubuntu22.04-x64.tgz ]]
  then
    wget https://github.com/unicode-org/icu/releases/download/release-75-1/icu4c-75_1-Ubuntu22.04-x64.tgz
  fi
}


function download_76_1() {
  if [[ ! -f icu4c-76_1-Ubuntu22.04-x64.tgz ]]
  then
    wget https://github.com/unicode-org/icu/releases/download/release-76-1/icu4c-76_1-Ubuntu22.04-x64.tgz
  fi
}

function download_77_1() {
  if [[ ! -f icu4c-77_1-Ubuntu22.04-x64.tgz ]]
  then
    wget https://github.com/unicode-org/icu/releases/download/release-77-1/icu4c-77_1-Ubuntu22.04-x64.tgz
  fi
}

function download_78_3() {
  if [[ ! -f icu4c-78.3-Ubuntu22.04-x64.tgz ]]
  then
    wget https://github.com/unicode-org/icu/releases/download/release-78.3/icu4c-78.3-Ubuntu22.04-x64.tgz
  fi
}

function download_79_1() {
  if [[ ! -f icu4c-79.1-Ubuntu24.04-x64.tgz ]]
  then
    wget https://github.com/unicode-org/icu/releases/download/release-79.1/icu4c-79.1-Ubuntu24.04-x64.tgz
  fi
}

 pushd gh-cache

 download_71_1
 download_72_1
 download_73_1
 download_74_1
 download_74_2
 download_75_1
 download_76_1
 download_77_1
 download_78_3
 download_79_1

 popd
