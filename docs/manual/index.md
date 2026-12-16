---
layout: default
title: Manual
lede: How to install Eight Bells, set it up and read what it shows.
---

{% for part in site.nav %}{% if part.title == "Manual" %}{% for item in part.pages %}
- [{{ item.title }}]({{ item.url | relative_url }}){% endfor %}{% endif %}{% endfor %}
