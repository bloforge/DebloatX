.PHONY: check test data patches site clean

# Runs every check. Same as scripts/check.sh.
check:
	bash scripts/check.sh

test:
	cargo test --all-targets
	node site/test/build-reg.test.ts
	python3 tools/check_versions.py
	python3 -m unittest discover -s tools -p 'test_*.py'

# Regenerates the catalog data the web page reads. Run it after changing a tweak.
data:
	cargo run -q --example catalog_json > site/data/catalog.json

# Regenerates the patch files. Run it after changing a tweak, then commit the result.
patches:
	cargo run -q -- export --preset safe --out patches/safe.reg
	cargo run -q -- export --preset all --out patches/all.reg

# Serves the web page at http://localhost:8000. It has to be served, not opened from a file.
site:
	python3 -m http.server 8000 --directory site

clean:
	cargo clean
	rm -rf dist
