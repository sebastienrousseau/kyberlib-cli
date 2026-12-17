# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:e320efad2feee2bfecffb45f497230a03a4c90a41707ed219eb2db5bd567f01b
COPY . $SRC/kyberlib-cli
WORKDIR $SRC/kyberlib-cli
COPY .clusterfuzzlite/build.sh $SRC/
