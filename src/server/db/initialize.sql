CREATE TABLE IF NOT EXISTS account(
  id SERIAL PRIMARY KEY,
  name VARCHAR NOT NULL UNIQUE,
  password VARCHAR NOT NULL
);

CREATE TABLE IF NOT EXISTS account_permission(
  account INT NOT NULL PRIMARY KEY,
  permission VARCHAR NOT NULL
);

CREATE TABLE IF NOT EXISTS evaluated_expression(
  id SERIAL PRIMARY KEY,
  account_id INT NOT NULL REFERENCES account(id),
  expression TEXT NOT NULL,
  result TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS script(
  id SERIAL PRIMARY KEY,
  name TEXT NOT NULL,
  permission TEXT NOT NULL
);

INSERT INTO script (name, permission) VALUES
  ('dummy', 'basic'),
  ('recorded', 'basic'),
  ('alttab', 'basic'),
  ('idle', 'basic'),
  ('wikipedia', 'licensed'),
  ('gmail', 'licensed');
