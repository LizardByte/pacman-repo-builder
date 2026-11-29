#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 4 ]]; then
    echo "Usage: $0 OWNER/REPO RELEASE_TAG REPOSITORY_NAME DESTINATION" >&2
    exit 2
fi

github_repo=$1
tag=$2
repository=$3
destination=$4
mkdir -p -- "$destination"
if ! assets=$(gh api "repos/$github_repo/releases/tags/$tag" --jq '.assets[].name' 2>&1); then
    if [[ $assets == *'(HTTP 404)'* ]]; then
        echo "No $tag snapshot yet. Build all recipes."
        exit 0
    fi
    printf '%s\n' "$assets" >&2
    exit 1
fi
if ! grep -Fxq build-state.yaml <<< "$assets"; then
    echo "Release $tag has no build state yet. Build all recipes."
    exit 0
fi

gh release download "$tag" --repo "$github_repo" --dir "$destination" \
    --pattern build-state.yaml --pattern build-context --pattern "$repository.db"
filenames=$(bsdtar -xOf "$destination/$repository.db" | awk '$0 == "%FILENAME%" { getline; print }')
mapfile -t archives <<< "$filenames"
patterns=()
for archive in "${archives[@]}"; do
    if [[ ! $archive =~ ^[a-zA-Z0-9@._+-]+\.pkg\.tar\.zst$ ]]; then
        printf 'Unexpected package name in the published database: %s\n' "$archive" >&2
        exit 1
    fi
    patterns+=(--pattern "$archive")
done
gh release download "$tag" --repo "$github_repo" --dir "$destination" "${patterns[@]}"
