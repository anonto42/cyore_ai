# Spec Delta

## ADDED Requirements

### Requirement: Reading documents
Cyore SHALL read a PDF, Word, OpenDocument, EPUB, HTML or text file the user names, through a
command it shows and that runs only after y, and SHALL keep its sections as local knowledge.

#### Scenario: Reading a PDF
- **WHEN** the user says "read ~/Documents/guide.pdf" and answers y
- **THEN** `pdftotext -enc UTF-8 <file> -` runs, and the sections are saved in the library

### Requirement: Answers from documents
Questions about what a read document says SHALL be answered by quoting its best-fitting section.

#### Scenario: Asking the book
- **WHEN** the user asks "what does the book say about tar"
- **THEN** the tar section is shown with the document's name

### Requirement: Commands from documents
Commands a document describes SHALL be offered as learned forms only under the rules for manuals,
and saved only after y.

#### Scenario: A command that writes
- **WHEN** a document describes `tar -c` ("creates a new archive")
- **THEN** it is not offered
