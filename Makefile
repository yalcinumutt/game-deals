.DEFAULT_GOAL := help
.PHONY: help install dev api web test lint fmt build start check clean

help: ## Show this help
	@awk 'BEGIN {FS = ":.*## "} /^[a-zA-Z_-]+:.*## / {printf "  \033[1m%-9s\033[0m %s\n", $$1, $$2}' $(MAKEFILE_LIST)

install: ## Install web dependencies
	cd web && pnpm install

dev: ## Run API (:3000) and web app (:5173) together; Ctrl-C stops both
	@trap 'trap - INT TERM EXIT; kill 0' INT TERM EXIT; \
	cargo run -q 2>&1 | awk '{print "[api] " $$0; fflush()}' & \
	(cd web && pnpm dev 2>&1 | awk '{print "[web] " $$0; fflush()}') & \
	wait

api: ## Run only the Rust API (:3000)
	cargo run

web: ## Run only the web app (:5173)
	cd web && pnpm dev

test: ## Run the Rust tests (needs DATABASE_URL in .env)
	cargo test

lint: ## Check formatting and lints for Rust and the web app
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings
	cd web && pnpm build && pnpm typecheck

fmt: ## Format Rust code
	cargo fmt

build: ## Build release API and production web app
	cargo build --release
	cd web && pnpm build

start: build ## Run the production build (API :3000, web :3001)
	@trap 'trap - INT TERM EXIT; kill 0' INT TERM EXIT; \
	./target/release/game-deals 2>&1 | awk '{print "[api] " $$0; fflush()}' & \
	(cd web && pnpm start 2>&1 | awk '{print "[web] " $$0; fflush()}') & \
	wait

check: lint test ## Everything CI runs

clean: ## Remove build output
	cargo clean
	rm -rf web/dist web/.output web/node_modules/.vite
