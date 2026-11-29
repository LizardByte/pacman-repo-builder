#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 3 || ! $1 =~ ^[a-z0-9][a-z0-9-]*$ ]]; then
    echo "Usage: $0 REPOSITORY_NAME SOURCE DESTINATION" >&2
    exit 2
fi

target=$1
repository=$(cd -- "$2" && pwd -P)
destination=$(cd -- "$(dirname -- "$3")" && pwd -P)/$(basename -- "$3")
if [[ -e $destination || -L $destination ]]; then
    printf 'Choose a new release output directory: %s\n' "$destination" >&2
    exit 1
fi

shopt -s nullglob
packages=()
for archive in "$repository"/*.pkg.tar "$repository"/*.pkg.tar.*; do
    if [[ -f $archive && ! -L $archive && $archive != *.sig ]]; then
        packages+=("$archive")
    fi
done
if (( ${#packages[@]} == 0 )); then
    printf 'No package archives found in %s\n' "$repository" >&2
    exit 1
fi

fingerprint=${PACMAN_SIGNING_FINGERPRINT:?Set PACMAN_SIGNING_FINGERPRINT to the primary key fingerprint}
if [[ ! $fingerprint =~ ^[[:xdigit:]]{40}$ ]]; then
    echo 'Use the full 40-digit OpenPGP fingerprint.' >&2
    exit 2
fi
private_key=${PACMAN_SIGNING_PRIVATE_KEY:?Set PACMAN_SIGNING_PRIVATE_KEY to the armored signing key}
passphrase=${PACMAN_SIGNING_PASSPHRASE:-}
unset PACMAN_SIGNING_PRIVATE_KEY PACMAN_SIGNING_PASSPHRASE

stage=$(mktemp -d -- "$destination.XXXXXX")
trap 'rm -rf -- "$stage"' EXIT
GNUPGHOME=$(mktemp -d)
export GNUPGHOME
trap 'gpgconf --kill gpg-agent || :; rm -rf -- "$stage" "$GNUPGHOME"' EXIT
assets=$stage/assets
mkdir -- "$assets"

printf '%s\n' "$private_key" | gpg --batch --import
unset private_key
gpg --batch --armor --export "$fingerprint" > "$assets/$target-signing-key.asc"
[[ -s $assets/$target-signing-key.asc ]]

sign_file() {
    local file=$1
    printf '%s\n' "$passphrase" | gpg --batch --no-tty --pinentry-mode loopback --passphrase-fd 0 \
        --local-user "$fingerprint" --detach-sign -- "$file"
}

archives=()
for package in "${packages[@]}"; do
    asset=$assets/${package##*/}
    cp -- "$package" "$asset"
    sign_file "$asset"
    archives+=("$asset")
done

# Index the signed archives so Pacman can read package signatures from the database.
repo-add --include-sigs "$assets/$target.db.tar.gz" "${archives[@]}"
for suffix in db files; do
    asset=$assets/$target.$suffix
    rm -- "$asset"
    cp -- "$asset.tar.gz" "$asset"
    sign_file "$asset"
    cp -- "$asset.sig" "$asset.tar.gz.sig"
done

for metadata in build-state.yaml build-context; do
    if [[ -f $repository/$metadata ]]; then
        cp -- "$repository/$metadata" "$assets/"
    fi
done
mv -T -- "$assets" "$destination"
