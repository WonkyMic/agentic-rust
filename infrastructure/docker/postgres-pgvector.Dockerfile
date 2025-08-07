# Custom PostgreSQL image with pgvector extension
FROM postgres:15-alpine

# Install build dependencies
RUN apk add --no-cache \
    build-base \
    clang15 \
    llvm15-dev \
    git \
    postgresql-dev && \
    ln -sf /usr/bin/clang-15 /usr/bin/clang-19 && \
    mkdir -p /usr/lib/llvm19/bin && \
    ln -sf /usr/lib/llvm15/bin/llvm-lto /usr/lib/llvm19/bin/llvm-lto

# Install pgvector extension
RUN git clone --branch v0.5.1 https://github.com/pgvector/pgvector.git /tmp/pgvector && \
    cd /tmp/pgvector && \
    make clean && \
    make OPTFLAGS="" && \
    make install && \
    rm -rf /tmp/pgvector

# Clean up build dependencies to reduce image size
RUN apk del build-base clang15 llvm15-dev git

# Copy initialization scripts
COPY ./infrastructure/database/*.sql /docker-entrypoint-initdb.d/

# Ensure scripts are executable and in correct order
RUN chmod +x /docker-entrypoint-initdb.d/*.sql
