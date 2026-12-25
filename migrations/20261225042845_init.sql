-- Add migration script here
CREATE TABLE categories (
    id   BLOB PRIMARY KEY NOT NULL,
    name TEXT NOT NULL
);

CREATE TABLE accounts(
    id   BLOB PRIMARY KEY NOT NULL,
    name TEXT NOT NULL
);


CREATE TABLE transactions (
    id BLOB PRIMARY KEY NOT NULL,

    kind TEXT NOT NULL
        CHECK (kind IN ('income', 'expense', 'transfer')),

    amount INTEGER NOT NULL
        CHECK (amount > 0),

    account_id BLOB REFERENCES accounts(id),
    category_id BLOB REFERENCES categories(id),

    from_account_id BLOB REFERENCES accounts(id),
    to_account_id BLOB REFERENCES accounts(id),

    description TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,

    CHECK (
        (
            kind IN ('income', 'expense')
            AND account_id IS NOT NULL
            AND category_id IS NOT NULL
            AND from_account_id IS NULL
            AND to_account_id IS NULL
        )
        OR
        (
            kind = 'transfer'
            AND account_id IS NULL
            AND category_id IS NULL
            AND from_account_id IS NOT NULL
            AND to_account_id IS NOT NULL
            AND from_account_id <> to_account_id
        )
    )
) STRICT;
