BINARY = target/release/gemini_client
DESTDIR = /usr/bin/gemini
DEST = $(DESTDIR)/gemini

copy:
	@if [ ! -d "$(DESTDIR)" ]; then \
		mkdir -p "$(DESTDIR)"; \
	fi
	cargo build --release
	sudo cp $(BINARY) $(DEST)
	sudo chmod +x $(DEST)

