#!/usr/bin/env python3
"""
测试数据生成脚本
用于生成测试用户和分数数据
"""

import json
import random
from datetime import datetime, timedelta

def generate_users(count=10):
    """生成测试用户数据"""
    users = []
    for i in range(1, count + 1):
        user = {
            "id": i,
            "username": f"testuser_{i:03d}",
            "email": f"testuser_{i:03d}@example.com",
            "password": f"TestPass{i:03d}!",
            "created_at": (datetime.now() - timedelta(days=random.randint(1, 30))).isoformat()
        }
        users.append(user)
    return users

def generate_scores(users, scores_per_user=5):
    """生成测试分数数据"""
    scores = []
    score_id = 1

    for user in users:
        user_scores = []
        base_score = random.randint(50, 200)

        for j in range(scores_per_user):
            # 生成递增的分数，模拟用户进步
            score_value = base_score + random.randint(-20, 100) + j * 10
            if score_value < 0:
                score_value = 0

            score = {
                "id": score_id,
                "user_id": user["id"],
                "username": user["username"],
                "score": score_value,
                "created_at": (datetime.now() - timedelta(
                    days=random.randint(0, 7),
                    hours=random.randint(0, 23),
                    minutes=random.randint(0, 59)
                )).isoformat()
            }
            user_scores.append(score)
            score_id += 1

        # 按分数排序，找到最高分
        user_scores.sort(key=lambda x: x["score"], reverse=True)
        user["highest_score"] = user_scores[0]["score"] if user_scores else 0
        user["total_games"] = len(user_scores)

        scores.extend(user_scores)

    return scores

def generate_leaderboard(scores, limit=20):
    """生成排行榜数据"""
    # 按分数排序，取前N名
    sorted_scores = sorted(scores, key=lambda x: x["score"], reverse=True)

    leaderboard = []
    for rank, score in enumerate(sorted_scores[:limit], 1):
        entry = {
            "rank": rank,
            "user_id": score["user_id"],
            "username": score["username"],
            "score": score["score"],
            "submitted_at": score["created_at"]
        }
        leaderboard.append(entry)

    return leaderboard

def generate_api_responses(users, scores, leaderboard):
    """生成API响应示例"""
    examples = {
        "register_success": {
            "method": "POST",
            "endpoint": "/api/register",
            "request": {
                "username": "newuser",
                "email": "newuser@example.com",
                "password": "NewPass123!"
            },
            "response": {
                "success": True,
                "data": {
                    "user": {
                        "id": 999,
                        "username": "newuser",
                        "email": "newuser@example.com",
                        "created_at": datetime.now().isoformat()
                    },
                    "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
                },
                "message": "注册成功"
            }
        },
        "login_success": {
            "method": "POST",
            "endpoint": "/api/login",
            "request": {
                "username": "testuser_001",
                "password": "TestPass001!"
            },
            "response": {
                "success": True,
                "data": {
                    "user": users[0] if users else {},
                    "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
                },
                "message": "登录成功"
            }
        },
        "submit_score": {
            "method": "POST",
            "endpoint": "/api/scores",
            "request": {
                "score": 250
            },
            "response": {
                "success": True,
                "data": {
                    "score": {
                        "id": 9999,
                        "user_id": 1,
                        "score": 250,
                        "rank": 5,
                        "created_at": datetime.now().isoformat()
                    },
                    "is_new_high_score": True,
                    "previous_high_score": 200
                },
                "message": "分数提交成功"
            }
        },
        "leaderboard": {
            "method": "GET",
            "endpoint": "/api/leaderboard?limit=10",
            "response": {
                "success": True,
                "data": {
                    "leaderboard": leaderboard[:10],
                    "pagination": {
                        "total": len(scores),
                        "limit": 10,
                        "offset": 0,
                        "has_more": len(scores) > 10
                    }
                }
            }
        }
    }
    return examples

def main():
    """主函数"""
    print("生成测试数据...")

    # 生成数据
    users = generate_users(10)
    scores = generate_scores(users, 5)
    leaderboard = generate_leaderboard(scores, 20)
    api_examples = generate_api_responses(users, scores, leaderboard)

    # 保存数据
    data = {
        "users": users,
        "scores": scores,
        "leaderboard": leaderboard,
        "api_examples": api_examples,
        "generated_at": datetime.now().isoformat(),
        "stats": {
            "total_users": len(users),
            "total_scores": len(scores),
            "top_score": leaderboard[0]["score"] if leaderboard else 0,
            "average_score": sum(s["score"] for s in scores) / len(scores) if scores else 0
        }
    }

    # 写入文件
    with open("test_data.json", "w", encoding="utf-8") as f:
        json.dump(data, f, indent=2, ensure_ascii=False)

    print(f"数据生成完成！")
    print(f"- 用户数量: {len(users)}")
    print(f"- 分数记录: {len(scores)}")
    print(f"- 最高分数: {leaderboard[0]['score'] if leaderboard else 0}")
    print(f"- 平均分数: {data['stats']['average_score']:.1f}")
    print(f"\n数据已保存到: test_data.json")

    # 生成SQL插入语句（可选）
    print("\n生成SQL插入语句...")
    with open("test_data.sql", "w", encoding="utf-8") as f:
        f.write("-- 测试用户数据\n")
        for user in users:
            f.write(f"INSERT INTO users (id, username, email, password_hash, highest_score, total_games, created_at) VALUES (\n")
            f.write(f"  {user['id']},\n")
            f.write(f"  '{user['username']}',\n")
            f.write(f"  '{user['email']}',\n")
            f.write(f"  'hashed_password_{user['id']:03d}', -- 实际应使用bcrypt哈希\n")
            f.write(f"  {user.get('highest_score', 0)},\n")
            f.write(f"  {user.get('total_games', 0)},\n")
            f.write(f"  '{user['created_at']}'\n")
            f.write(f");\n\n")

        f.write("\n-- 测试分数数据\n")
        for score in scores:
            f.write(f"INSERT INTO scores (id, user_id, score, created_at) VALUES (\n")
            f.write(f"  {score['id']},\n")
            f.write(f"  {score['user_id']},\n")
            f.write(f"  {score['score']},\n")
            f.write(f"  '{score['created_at']}'\n")
            f.write(f");\n")

    print(f"SQL语句已保存到: test_data.sql")

if __name__ == "__main__":
    main()