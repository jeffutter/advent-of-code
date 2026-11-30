# make day          scaffold today's puzzle (Eastern time) and fetch its input
# make day DAY=5    the same for a specific day
# make watch        re-run the latest day's tests on save (DAY=5 to pick one)
#
# `make day` is safe to repeat, e.g. after fixing a missing or expired cookie.

year := 2026

.PHONY: day watch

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
	cargo run --quiet -p util --bin fetch -- $$n

watch:
	@n="$(DAY)"; \
	if [ -n "$$n" ]; then name=$$(printf 'day%02d' "$${n#0}"); \
	else name=$(lastword $(sort $(wildcard day[0-9][0-9]))); fi; \
	exec bacon test -- -p $$name
