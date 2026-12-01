.PHONY: check verify test test-rust-admission
check: test
verify:
	python3 -I -B tools/verify.py
test:
	python3 -I -B tools/check.py
test-rust-admission:
	bash tools/test-admission.sh
