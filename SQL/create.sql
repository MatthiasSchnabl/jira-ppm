CREATE TYPE user_role AS ENUM(
  'admin',
  'user'
  );


CREATE TYPE abteilung AS ENUM (
'it',
'ecommerce',
'retail',
'wholesale'
);
Drop Type Abteilung;
Drop Type user_role;
Drop table users;

CREATE TABLE IF NOT EXISTS users (
  email            TEXT PRIMARY KEY,
  display_name     TEXT NULL,
  department       abteilung NOT NULL,

  jira_status      BOOLEAN NULL,
  jira_user_id     TEXT NULL,

  user_app_status  BOOLEAN NOT NULL DEFAULT TRUE,
  user_role        user_role NOT NULL,

  jira_sync        BOOLEAN NOT NULL DEFAULT FALSE
);
