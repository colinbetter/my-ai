-- 测试用户数据
INSERT INTO users (id, username, email, password_hash, highest_score, total_games, created_at) VALUES (
  1,
  'testuser_001',
  'testuser_001@example.com',
  'hashed_password_001', -- 实际应使用bcrypt哈希
  253,
  5,
  '2026-03-14T17:03:53.077466'
);

INSERT INTO users (id, username, email, password_hash, highest_score, total_games, created_at) VALUES (
  2,
  'testuser_002',
  'testuser_002@example.com',
  'hashed_password_002', -- 实际应使用bcrypt哈希
  247,
  5,
  '2026-03-02T17:03:53.077513'
);

INSERT INTO users (id, username, email, password_hash, highest_score, total_games, created_at) VALUES (
  3,
  'testuser_003',
  'testuser_003@example.com',
  'hashed_password_003', -- 实际应使用bcrypt哈希
  185,
  5,
  '2026-03-18T17:03:53.077532'
);

INSERT INTO users (id, username, email, password_hash, highest_score, total_games, created_at) VALUES (
  4,
  'testuser_004',
  'testuser_004@example.com',
  'hashed_password_004', -- 实际应使用bcrypt哈希
  160,
  5,
  '2026-03-05T17:03:53.077541'
);

INSERT INTO users (id, username, email, password_hash, highest_score, total_games, created_at) VALUES (
  5,
  'testuser_005',
  'testuser_005@example.com',
  'hashed_password_005', -- 实际应使用bcrypt哈希
  217,
  5,
  '2026-03-15T17:03:53.077549'
);

INSERT INTO users (id, username, email, password_hash, highest_score, total_games, created_at) VALUES (
  6,
  'testuser_006',
  'testuser_006@example.com',
  'hashed_password_006', -- 实际应使用bcrypt哈希
  191,
  5,
  '2026-03-05T17:03:53.077556'
);

INSERT INTO users (id, username, email, password_hash, highest_score, total_games, created_at) VALUES (
  7,
  'testuser_007',
  'testuser_007@example.com',
  'hashed_password_007', -- 实际应使用bcrypt哈希
  259,
  5,
  '2026-02-17T17:03:53.077574'
);

INSERT INTO users (id, username, email, password_hash, highest_score, total_games, created_at) VALUES (
  8,
  'testuser_008',
  'testuser_008@example.com',
  'hashed_password_008', -- 实际应使用bcrypt哈希
  252,
  5,
  '2026-03-06T17:03:53.077581'
);

INSERT INTO users (id, username, email, password_hash, highest_score, total_games, created_at) VALUES (
  9,
  'testuser_009',
  'testuser_009@example.com',
  'hashed_password_009', -- 实际应使用bcrypt哈希
  168,
  5,
  '2026-02-20T17:03:53.077587'
);

INSERT INTO users (id, username, email, password_hash, highest_score, total_games, created_at) VALUES (
  10,
  'testuser_010',
  'testuser_010@example.com',
  'hashed_password_010', -- 实际应使用bcrypt哈希
  187,
  5,
  '2026-03-15T17:03:53.077594'
);


-- 测试分数数据
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  2,
  1,
  253,
  '2026-03-12T18:58:53.077627'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  4,
  1,
  248,
  '2026-03-14T06:45:53.077647'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  5,
  1,
  214,
  '2026-03-15T16:20:53.077655'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  3,
  1,
  198,
  '2026-03-18T00:14:53.077638'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  1,
  1,
  194,
  '2026-03-12T05:51:53.077605'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  9,
  2,
  247,
  '2026-03-12T14:45:53.077700'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  7,
  2,
  197,
  '2026-03-16T12:04:53.077685'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  8,
  2,
  197,
  '2026-03-19T00:42:53.077693'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  10,
  2,
  197,
  '2026-03-13T13:25:53.077707'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  6,
  2,
  141,
  '2026-03-16T05:08:53.077678'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  15,
  3,
  185,
  '2026-03-18T23:01:53.077749'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  14,
  3,
  121,
  '2026-03-12T11:32:53.077742'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  12,
  3,
  115,
  '2026-03-13T22:40:53.077728'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  13,
  3,
  115,
  '2026-03-17T23:23:53.077735'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  11,
  3,
  78,
  '2026-03-17T08:01:53.077721'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  19,
  4,
  160,
  '2026-03-12T03:51:53.077786'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  17,
  4,
  146,
  '2026-03-14T17:12:53.077768'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  20,
  4,
  129,
  '2026-03-15T07:45:53.077793'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  18,
  4,
  110,
  '2026-03-18T20:31:53.077775'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  16,
  4,
  68,
  '2026-03-15T13:40:53.077761'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  24,
  5,
  217,
  '2026-03-19T13:36:53.077825'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  22,
  5,
  204,
  '2026-03-12T16:22:53.077810'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  25,
  5,
  189,
  '2026-03-18T17:37:53.077832'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  23,
  5,
  179,
  '2026-03-11T22:36:53.077818'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  21,
  5,
  115,
  '2026-03-19T08:02:53.077803'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  30,
  6,
  191,
  '2026-03-13T12:18:53.077870'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  29,
  6,
  183,
  '2026-03-12T20:49:53.077863'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  28,
  6,
  121,
  '2026-03-14T18:28:53.077856'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  26,
  6,
  73,
  '2026-03-15T05:25:53.077841'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  27,
  6,
  72,
  '2026-03-17T08:33:53.077849'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  34,
  7,
  259,
  '2026-03-12T11:06:53.077900'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  35,
  7,
  216,
  '2026-03-18T08:19:53.077907'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  33,
  7,
  213,
  '2026-03-18T02:18:53.077893'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  31,
  7,
  211,
  '2026-03-14T01:55:53.077880'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  32,
  7,
  208,
  '2026-03-11T23:26:53.077886'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  39,
  8,
  252,
  '2026-03-14T15:56:53.077942'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  38,
  8,
  248,
  '2026-03-13T19:50:53.077935'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  37,
  8,
  192,
  '2026-03-14T01:18:53.077928'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  40,
  8,
  183,
  '2026-03-16T08:07:53.077949'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  36,
  8,
  142,
  '2026-03-18T14:30:53.077921'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  42,
  9,
  168,
  '2026-03-12T07:36:53.077967'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  44,
  9,
  142,
  '2026-03-13T19:18:53.077983'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  45,
  9,
  139,
  '2026-03-16T07:41:53.077990'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  43,
  9,
  117,
  '2026-03-15T14:08:53.077973'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  41,
  9,
  102,
  '2026-03-12T17:52:53.077960'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  50,
  10,
  187,
  '2026-03-14T20:19:53.078027'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  46,
  10,
  170,
  '2026-03-17T04:10:53.078000'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  48,
  10,
  143,
  '2026-03-14T07:00:53.078013'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  47,
  10,
  137,
  '2026-03-17T15:26:53.078006'
);
INSERT INTO scores (id, user_id, score, created_at) VALUES (
  49,
  10,
  101,
  '2026-03-14T09:39:53.078020'
);
