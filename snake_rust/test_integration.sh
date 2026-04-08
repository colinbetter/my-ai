#!/bin/bash

# Snake Rust 集成测试脚本
# 测试后端API的所有端点

set -e

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# 基础URL
BASE_URL="http://localhost:8080"
API_URL="$BASE_URL/api"

# 测试计数器
TESTS_PASSED=0
TESTS_FAILED=0

# 存储测试数据
TEST_USERNAME="testuser_$(date +%s)"
TEST_EMAIL="test_$(date +%s)@example.com"
TEST_PASSWORD="TestPassword123!"
JWT_TOKEN=""
USER_ID=""

# 打印分隔线
print_separator() {
    echo "================================================"
}

# 打印测试结果
print_result() {
    local test_name="$1"
    local status="$2"
    local message="$3"

    if [ "$status" -eq 0 ]; then
        echo -e "${GREEN}✓ PASS${NC}: $test_name - $message"
        ((TESTS_PASSED++))
    else
        echo -e "${RED}✗ FAIL${NC}: $test_name - $message"
        ((TESTS_FAILED++))
    fi
}

# 健康检查测试
test_health_check() {
    print_separator
    echo "测试 1: 健康检查端点"

    response=$(curl -s -o /dev/null -w "%{http_code}" "$BASE_URL/health")

    if [ "$response" -eq 200 ]; then
        print_result "健康检查" 0 "服务器正常运行"
    else
        print_result "健康检查" 1 "服务器返回状态码: $response"
    fi
}

# 用户注册测试
test_register() {
    print_separator
    echo "测试 2: 用户注册"

    local register_data=$(cat <<EOF
{
    "username": "$TEST_USERNAME",
    "email": "$TEST_EMAIL",
    "password": "$TEST_PASSWORD"
}
EOF
)

    response=$(curl -s -w "\n%{http_code}" \
        -X POST \
        -H "Content-Type: application/json" \
        -d "$register_data" \
        "$API_URL/auth/register")

    http_code=$(echo "$response" | tail -n1)
    response_body=$(echo "$response" | head -n -1)

    if [ "$http_code" -eq 200 ]; then
        JWT_TOKEN=$(echo "$response_body" | jq -r '.token')
        USER_ID=$(echo "$response_body" | jq -r '.user.id')
        print_result "用户注册" 0 "用户注册成功: $TEST_USERNAME"
        echo "获取到JWT令牌: ${JWT_TOKEN:0:20}..."
        echo "用户ID: $USER_ID"
    else
        print_result "用户注册" 1 "注册失败: HTTP $http_code"
        echo "响应: $response_body"
    fi
}

# 重复注册测试（应该失败）
test_duplicate_register() {
    print_separator
    echo "测试 3: 重复注册（应该失败）"

    local register_data=$(cat <<EOF
{
    "username": "$TEST_USERNAME",
    "email": "$TEST_EMAIL",
    "password": "$TEST_PASSWORD"
}
EOF
)

    response=$(curl -s -w "\n%{http_code}" \
        -X POST \
        -H "Content-Type: application/json" \
        -d "$register_data" \
        "$API_URL/auth/register")

    http_code=$(echo "$response" | tail -n1)
    response_body=$(echo "$response" | head -n -1)

    if [ "$http_code" -eq 400 ]; then
        print_result "重复注册" 0 "正确拒绝重复注册"
    else
        print_result "重复注册" 1 "应该返回400但返回了: $http_code"
    fi
}

# 用户登录测试
test_login() {
    print_separator
    echo "测试 4: 用户登录"

    local login_data=$(cat <<EOF
{
    "email": "$TEST_EMAIL",
    "password": "$TEST_PASSWORD"
}
EOF
)

    response=$(curl -s -w "\n%{http_code}" \
        -X POST \
        -H "Content-Type: application/json" \
        -d "$login_data" \
        "$API_URL/auth/login")

    http_code=$(echo "$response" | tail -n1)
    response_body=$(echo "$response" | head -n -1)

    if [ "$http_code" -eq 200 ]; then
        new_token=$(echo "$response_body" | jq -r '.token')
        if [ ! -z "$new_token" ]; then
            JWT_TOKEN="$new_token"
            print_result "用户登录" 0 "登录成功，获取新令牌"
        else
            print_result "用户登录" 1 "登录成功但未返回令牌"
        fi
    else
        print_result "用户登录" 1 "登录失败: HTTP $http_code"
    fi
}

# 错误密码登录测试
test_wrong_password_login() {
    print_separator
    echo "测试 5: 错误密码登录（应该失败）"

    local login_data=$(cat <<EOF
{
    "email": "$TEST_EMAIL",
    "password": "WrongPassword123!"
}
EOF
)

    response=$(curl -s -w "\n%{http_code}" \
        -X POST \
        -H "Content-Type: application/json" \
        -d "$login_data" \
        "$API_URL/auth/login")

    http_code=$(echo "$response" | tail -n1)

    if [ "$http_code" -eq 401 ]; then
        print_result "错误密码登录" 0 "正确拒绝错误密码"
    else
        print_result "错误密码登录" 1 "应该返回401但返回了: $http_code"
    fi
}

# 获取当前用户信息测试
test_get_current_user() {
    print_separator
    echo "测试 6: 获取当前用户信息"

    if [ -z "$JWT_TOKEN" ]; then
        print_result "获取用户信息" 1 "没有JWT令牌"
        return
    fi

    response=$(curl -s -w "\n%{http_code}" \
        -X GET \
        -H "Content-Type: application/json" \
        -H "Authorization: Bearer $JWT_TOKEN" \
        "$API_URL/auth/me")

    http_code=$(echo "$response" | tail -n1)
    response_body=$(echo "$response" | head -n -1)

    if [ "$http_code" -eq 200 ]; then
        username=$(echo "$response_body" | jq -r '.username')
        if [ "$username" = "$TEST_USERNAME" ]; then
            print_result "获取用户信息" 0 "成功获取用户信息: $username"
        else
            print_result "获取用户信息" 1 "用户名不匹配: $username"
        fi
    else
        print_result "获取用户信息" 1 "获取失败: HTTP $http_code"
    fi
}

# 无令牌访问保护端点测试
test_protected_endpoint_without_token() {
    print_separator
    echo "测试 7: 无令牌访问保护端点（应该失败）"

    response=$(curl -s -w "\n%{http_code}" \
        -X GET \
        -H "Content-Type: application/json" \
        "$API_URL/auth/me")

    http_code=$(echo "$response" | tail -n1)

    if [ "$http_code" -eq 401 ]; then
        print_result "无令牌访问" 0 "正确拒绝无令牌访问"
    else
        print_result "无令牌访问" 1 "应该返回401但返回了: $http_code"
    fi
}

# 提交分数测试
test_submit_score() {
    print_separator
    echo "测试 8: 提交游戏分数"

    if [ -z "$JWT_TOKEN" ]; then
        print_result "提交分数" 1 "没有JWT令牌"
        return
    fi

    local score_data=$(cat <<EOF
{
    "score": 1500,
    "snake_length": 15,
    "game_duration": 120
}
EOF
)

    response=$(curl -s -w "\n%{http_code}" \
        -X POST \
        -H "Content-Type: application/json" \
        -H "Authorization: Bearer $JWT_TOKEN" \
        -d "$score_data" \
        "$API_URL/scores")

    http_code=$(echo "$response" | tail -n1)
    response_body=$(echo "$response" | head -n -1)

    if [ "$http_code" -eq 201 ]; then
        score_id=$(echo "$response_body" | jq -r '.id')
        score_value=$(echo "$response_body" | jq -r '.score')
        print_result "提交分数" 0 "成功提交分数: $score_value (ID: $score_id)"
    else
        print_result "提交分数" 1 "提交失败: HTTP $http_code"
        echo "响应: $response_body"
    fi
}

# 获取个人最佳成绩测试
test_get_personal_best() {
    print_separator
    echo "测试 9: 获取个人最佳成绩"

    if [ -z "$JWT_TOKEN" ]; then
        print_result "获取最佳成绩" 1 "没有JWT令牌"
        return
    fi

    response=$(curl -s -w "\n%{http_code}" \
        -X GET \
        -H "Content-Type: application/json" \
        -H "Authorization: Bearer $JWT_TOKEN" \
        "$API_URL/scores/me")

    http_code=$(echo "$response" | tail -n1)
    response_body=$(echo "$response" | head -n -1)

    if [ "$http_code" -eq 200 ]; then
        print_result "获取最佳成绩" 0 "成功获取个人最佳成绩"
        echo "最佳成绩: $response_body"
    else
        print_result "获取最佳成绩" 1 "获取失败: HTTP $http_code"
    fi
}

# 获取游戏历史测试
test_get_game_history() {
    print_separator
    echo "测试 10: 获取游戏历史"

    if [ -z "$JWT_TOKEN" ]; then
        print_result "获取游戏历史" 1 "没有JWT令牌"
        return
    fi

    response=$(curl -s -w "\n%{http_code}" \
        -X GET \
        -H "Content-Type: application/json" \
        -H "Authorization: Bearer $JWT_TOKEN" \
        "$API_URL/scores/history?limit=5")

    http_code=$(echo "$response" | tail -n1)
    response_body=$(echo "$response" | head -n -1)

    if [ "$http_code" -eq 200 ]; then
        print_result "获取游戏历史" 0 "成功获取游戏历史"
    else
        print_result "获取游戏历史" 1 "获取失败: HTTP $http_code"
    fi
}

# 获取排行榜测试
test_get_leaderboard() {
    print_separator
    echo "测试 11: 获取排行榜"

    response=$(curl -s -w "\n%{http_code}" \
        -X GET \
        -H "Content-Type: application/json" \
        "$API_URL/scores/leaderboard?limit=10")

    http_code=$(echo "$response" | tail -n1)
    response_body=$(echo "$response" | head -n -1)

    if [ "$http_code" -eq 200 ]; then
        print_result "获取排行榜" 0 "成功获取排行榜"
    else
        print_result "获取排行榜" 1 "获取失败: HTTP $http_code"
    fi
}

# 获取用户统计测试
test_get_user_stats() {
    print_separator
    echo "测试 12: 获取用户统计"

    if [ -z "$JWT_TOKEN" ]; then
        print_result "获取用户统计" 1 "没有JWT令牌"
        return
    fi

    response=$(curl -s -w "\n%{http_code}" \
        -X GET \
        -H "Content-Type: application/json" \
        -H "Authorization: Bearer $JWT_TOKEN" \
        "$API_URL/scores/stats")

    http_code=$(echo "$response" | tail -n1)
    response_body=$(echo "$response" | head -n -1)

    if [ "$http_code" -eq 200 ]; then
        print_result "获取用户统计" 0 "成功获取用户统计"
        echo "用户统计: $response_body"
    else
        print_result "获取用户统计" 1 "获取失败: HTTP $http_code"
    fi
}

# 提交多个分数测试
test_submit_multiple_scores() {
    print_separator
    echo "测试 13: 提交多个分数"

    if [ -z "$JWT_TOKEN" ]; then
        print_result "提交多个分数" 1 "没有JWT令牌"
        return
    fi

    local scores=(500 800 1200 2000 3000)
    local submitted=0

    for score in "${scores[@]}"; do
        local score_data=$(cat <<EOF
{
    "score": $score,
    "snake_length": $((score / 100)),
    "game_duration": $((score / 10))
}
EOF
)

        response=$(curl -s -w "\n%{http_code}" \
            -X POST \
            -H "Content-Type: application/json" \
            -H "Authorization: Bearer $JWT_TOKEN" \
            -d "$score_data" \
            "$API_URL/scores")

        http_code=$(echo "$response" | tail -n1)

        if [ "$http_code" -eq 201 ]; then
            ((submitted++))
        fi
    done

    if [ "$submitted" -eq 5 ]; then
        print_result "提交多个分数" 0 "成功提交5个分数"
    else
        print_result "提交多个分数" 1 "只提交了 $submitted/5 个分数"
    fi
}

# 验证排行榜排序测试
test_leaderboard_sorting() {
    print_separator
    echo "测试 14: 验证排行榜排序"

    response=$(curl -s \
        -X GET \
        -H "Content-Type: application/json" \
        "$API_URL/scores/leaderboard?limit=5")

    # 提取分数并检查是否按降序排列
    scores=$(echo "$response" | jq -r '.[].score' | head -5)

    prev_score=999999
    all_descending=true

    for score in $scores; do
        if [ "$score" -gt "$prev_score" ]; then
            all_descending=false
            break
        fi
        prev_score=$score
    done

    if [ "$all_descending" = true ] && [ ! -z "$scores" ]; then
        print_result "排行榜排序" 0 "排行榜正确按分数降序排列"
    else
        print_result "排行榜排序" 1 "排行榜排序不正确"
        echo "分数: $scores"
    fi
}

# 清理测试数据（可选）
cleanup_test_data() {
    print_separator
    echo "清理测试数据..."

    # 注意：在实际生产环境中，应该通过API删除测试用户
    # 这里只是演示，实际应该实现删除用户的API端点
    echo "测试数据清理完成（在实际环境中应通过API删除）"
}

# 运行所有测试
run_all_tests() {
    echo -e "${YELLOW}开始Snake Rust集成测试${NC}"
    echo "测试服务器: $BASE_URL"
    echo "测试用户: $TEST_USERNAME"
    echo ""

    # 运行测试
    test_health_check
    test_register
    test_duplicate_register
    test_login
    test_wrong_password_login
    test_get_current_user
    test_protected_endpoint_without_token
    test_submit_score
    test_get_personal_best
    test_get_game_history
    test_get_leaderboard
    test_get_user_stats
    test_submit_multiple_scores
    test_leaderboard_sorting

    # 清理
    # cleanup_test_data

    # 打印总结
    print_separator
    echo -e "${YELLOW}测试总结${NC}"
    echo "总测试数: $((TESTS_PASSED + TESTS_FAILED))"
    echo -e "${GREEN}通过: $TESTS_PASSED${NC}"
    echo -e "${RED}失败: $TESTS_FAILED${NC}"

    if [ $TESTS_FAILED -eq 0 ]; then
        echo -e "${GREEN}所有测试通过！${NC}"
        return 0
    else
        echo -e "${RED}有测试失败！${NC}"
        return 1
    fi
}

# 检查依赖
check_dependencies() {
    local missing_deps=()

    # 检查curl
    if ! command -v curl &> /dev/null; then
        missing_deps+=("curl")
    fi

    # 检查jq
    if ! command -v jq &> /dev/null; then
        missing_deps+=("jq")
    fi

    if [ ${#missing_deps[@]} -ne 0 ]; then
        echo -e "${RED}缺少依赖: ${missing_deps[*]}${NC}"
        echo "请安装缺少的依赖后重试"
        exit 1
    fi
}

# 主函数
main() {
    check_dependencies

    # 检查服务器是否运行
    if ! curl -s "$BASE_URL/health" > /dev/null; then
        echo -e "${YELLOW}警告: 服务器可能未运行在 $BASE_URL${NC}"
        echo "请确保后端服务器正在运行"
        echo "在snake_rust/backend目录运行: cargo run"
        read -p "继续测试? (y/n): " -n 1 -r
        echo
        if [[ ! $REPLY =~ ^[Yy]$ ]]; then
            exit 1
        fi
    fi

    run_all_tests
}

# 运行主函数
main "$@"