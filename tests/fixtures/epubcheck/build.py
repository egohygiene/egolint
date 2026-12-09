#!/usr/bin/env python3
"""Deterministic synthetic EPUB test data; no user/publication assets."""

import pathlib
import sys
import zipfile


def build(destination, variant="valid"):
    files = {
        "mimetype": "application/epub+zip",
        "META-INF/container.xml": '<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="EPUB/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>',
        "EPUB/package.opf": """<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="book" xml:lang="en"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="book">urn:uuid:00000000-0000-4000-8000-000000000077</dc:identifier><dc:title>Synthetic fixed layout fixture</dc:title><dc:language>en</dc:language><meta property="dcterms:modified">2026-01-01T00:00:00Z</meta><meta property="rendition:layout">pre-paginated</meta></metadata><manifest><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/><item id="page" href="page.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="page"/></spine></package>""",
        "EPUB/nav.xhtml": """<?xml version="1.0"?><html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" lang="en" xml:lang="en"><head><title>Contents</title><meta name="viewport" content="width=600,height=800"/></head><body><nav epub:type="toc"><h1>Contents</h1><ol><li><a href="page.xhtml">Page</a></li></ol></nav></body></html>""",
        "EPUB/page.xhtml": """<?xml version="1.0"?><html xmlns="http://www.w3.org/1999/xhtml" lang="en" xml:lang="en"><head><title>Page</title><meta name="viewport" content="width=600,height=800"/></head><body><h1>Synthetic page</h1></body></html>""",
    }
    if variant == "missing-package":
        del files["EPUB/package.opf"]
    elif variant == "broken-reference":
        files["EPUB/nav.xhtml"] = files["EPUB/nav.xhtml"].replace(
            'href="page.xhtml"', 'href="absent.xhtml"'
        )
    elif variant != "valid":
        raise ValueError("unknown fixture")  # noqa: TRY003 -- Fixed test recipe variants.
    with zipfile.ZipFile(destination, "w") as archive:
        for name, data in files.items():
            entry = zipfile.ZipInfo(name, (2026, 1, 1, 0, 0, 0))
            entry.compress_type = zipfile.ZIP_STORED
            entry.external_attr = 0o100644 << 16
            archive.writestr(entry, data.encode())


if __name__ == "__main__":
    build(pathlib.Path(sys.argv[1]), sys.argv[2] if len(sys.argv) > 2 else "valid")
