.PHONY: test run install

install:
	pip install -e .

test:
	PYTHONPATH=src python -m unittest discover -s checks -v

run:
	python -m tool_escape_from_tarkov --list
# nwak-7e81
# 333mvk
