#!/usr/bin/env bash
# Builds the site into dist/ for GitHub Pages, where it lives in a folder.
# Usage: .github/build-pages.sh /CryptoLab
set -euo pipefail
base=${1:?give the folder, such as /CryptoLab}
cd "$(dirname "$0")/.."

SITE_BASE=$base trunk build --release --public-url "$base/"

# Links that Trunk does not manage.
sed -i "s#href=\"/\(fonts\|apple-touch-icon\)#href=\"$base/\1#g" dist/index.html

# Pages has no fallback for unknown paths, so give every known page its own file.
pages=(design learn algorithms algorithms/compare algorithms/caesar algorithms/atbash algorithms/affine algorithms/vigenere algorithms/hill algorithms/rail-fence algorithms/columnar algorithms/des maths)
for lesson in content/*/*.md; do
    [[ $lesson == content/maths/* || $lesson == content/algorithms/* ]] && continue
    lesson=${lesson#content/}
    pages+=("learn/${lesson%.md}")
done
for concept in content/maths/*.md; do
    concept=${concept#content/}
    pages+=("${concept%.md}")
done
for page in "${pages[@]}"; do
    mkdir -p "dist/$(dirname "$page")"
    cp dist/index.html "dist/$page.html"
done
cp dist/index.html dist/404.html
