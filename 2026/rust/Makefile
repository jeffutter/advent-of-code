# make day          scaffold today's puzzle (Eastern time) and fetch its input
# make day DAY=5    the same for a specific day
# make examples     fill the latest day's example tests (DAY=5 to pick one);
#                   run it again after part 1 to get the part 2 answer
# make watch        re-run the latest day's tests on save (DAY=5 to pick one)
#
# `make day` is safe to repeat, e.g. after fixing a missing or expired cookie.

year := 2026

.PHONY: day examples watch

latest := $(patsubst day%,%,$(lastword $(sort $(wildcard day[0-9][0-9]))))

day:
	@set -e; \
	n="$(DAY)"; \
	if [ -z "$$n" ]; then \
		today=$$(TZ=America/New_York date +%Y-%m-%-d); \
		case $$today in \
			$(year)-12-[1-9] | $(year)-12-1[0-2]) n=$${today##*-} ;; \
			*) echo "No puzzle today ($$today Eastern). Use: make day DAY=n" >&2; exit 1 ;; \
		esac; \
	fi; \
	n=$${n#0}; \
	case $$n in \
		[1-9] | 1[0-2]) ;; \
		*) echo "DAY must be 1-12, got '$(DAY)'" >&2; exit 1 ;; \
	esac; \
	name=$$(printf 'day%02d' "$$n"); \
	set -x; \
	[ -d $$name ] || cargo generate --path ../../rust-template --name $$name; \
	cargo add --quiet --path ./$$name; \
	sed -i -e "s/\/\/ \($$name\)/\1/" src/main.rs; \
	cargo build; \
	cargo run --quiet -p util --bin fetch -- $$n; \
	cargo run --quiet -p util --bin fill_examples -- $$n

examples:
	@n=$(or $(DAY),$(latest)); cargo run --quiet -p util --bin fill_examples -- $${n#0}

watch:
	@n=$(or $(DAY),$(latest)); exec bacon test -- -p $$(printf 'day%02d' "$${n#0}")
