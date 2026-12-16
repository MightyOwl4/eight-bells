# The site's preview: the Ruby that GitHub Pages runs.
# https://pages.github.com/versions/
FROM ruby:3.3-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends build-essential git libssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /site
COPY Gemfile ./
RUN bundle install

EXPOSE 4000
CMD ["bundle", "exec", "jekyll", "serve", "--host", "0.0.0.0", "--force_polling", "--baseurl", ""]
