CREATE TABLE deals (
    id              BIGSERIAL PRIMARY KEY,
    title           TEXT             NOT NULL CHECK (btrim(title) <> ''),
    metacritic_link TEXT,
    is_on_sale      BOOLEAN          NOT NULL DEFAULT FALSE,
    thumbnail       TEXT             NOT NULL,
    deal_rating     DOUBLE PRECISION NOT NULL CHECK (deal_rating BETWEEN 0 AND 10),
    created_at      TIMESTAMPTZ      NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ      NOT NULL DEFAULT now()
);

CREATE INDEX deals_is_on_sale_idx ON deals (is_on_sale);
