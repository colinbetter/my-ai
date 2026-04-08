#!/bin/bash

# Snake Rust 安全测试脚本
# 测试API的安全性和数据完整性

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

# 测试SQL注入防护
test_sql_injection() {
    print_separator
    echo "安全测试 1: SQL注入防护测试"

    # 测试注册时的SQL注入
    local sql_injection_data=$(cat <<EOF
{
    "username": "test' OR '1'='1",
    "email": "sql@example.com",
    "password": "Password123!"
}
EOF
)

    response=$(curl -s -w "\n%{http_code}" \
        -X POST \
        -H "Content-Type: application/json" \
        -d "$sql_injection_data" \
        "$API_URL/auth/register")

    http_code=$(echo "$response" | tail -n1)

    if [ "$http_code" -eq 400 ]; then
        print_result "SQL注入防护" 0 "正确拒绝SQL注入尝试"
    else
        print_result "SQL注入防护" 1 "可能未正确防护SQL注入: HTTP $http_code"
    fi
}

# 测试XSS防护
test_xss_protection() {
    print_separator
    echo "安全测试 2: XSS防护测试"

    # 测试XSS payload
    local xss_data=$(cat <<EOF
{
    "username": "<script>alert('xss')</script>",
    "email": "xss@example.com",
    "password": "Password123!"
}
EOF
)

    response=$(curl -s -w "\n%{http_code}" \
        -X POST \
        -H "Content-Type: application/json" \
        -d "$xss_data" \
        "$API_URL/auth/register")

    http_code=$(echo "$response" | tail -n1)

    if [ "$http_code" -eq 400 ]; then
        print_result "XSS防护" 0 "正确拒绝XSS尝试"
    else
        print_result "XSS防护" 1 "可能未正确防护XSS: HTTP $http_code"
    fi
}

# 测试密码强度验证
test_password_strength() {
    print_separator
    echo "安全测试 3: 密码强度验证"

    # 测试弱密码
    local weak_password_data=$(cat <<EOF
{
    "username": "weakpassuser",
    "email": "weak@example.com",
    "password": "123"
}
EOF
)

    response=$(curl -s -w "\n%{http_code}" \
        -X POST \
        -H "Content-Type: application/json" \
        -d "$weak_password_data" \
        "$API_URL/auth/register")

    http_code=$(echo "$response" | tail -n1)

    if [ "$http_code" -eq 400 ]; then
        print_result "密码强度验证" 0 "正确拒绝弱密码"
    else
        print_result "密码强度验证" 1 "可能未验证密码强度: HTTP $http_code"
    fi
}

# 测试JWT令牌验证
test_jwt_validation() {
    print_separator
    echo "安全测试 4: JWT令牌验证"

    # 创建测试用户
    local test_user="security_user_$(date +%s)"
    local test_email="security_$(date +%s)@example.com"
    local test_password="SecurePassword123!"

    local register_data=$(cat <<EOF
{
    "username": "$test_user",
    "email": "$test_email",
    "password": "$test_password"
}
EOF
)

    # 注册用户
    response=$(curl -s \
        -X POST \
        -H "Content-Type: application/json" \
        -d "$register_data" \
        "$API_URL/auth/register")

    token=$(echo "$response" | jq -r '.token')

    if [ -z "$token" ] || [ "$token" = "null" ]; then
        print_result "JWT令牌生成" 1 "未生成JWT令牌"
        return
    fi

    print_result "JWT令牌生成" 0 "成功生成JWT令牌"

    # 测试篡改的令牌
    local tampered_token="${token:0:${#token}-5}aaaaa"

    response=$(curl -s -w "\n%{http_code}" \
        -X GET \
        -H "Content-Type: application/json" \
        -H "Authorization: Bearer $tampered_token" \
        "$API_URL/auth/me")

    http_code=$(echo "$response" | tail -n1)

    if [ "$http_code" -eq 401 ]; then
        print_result "JWT篡改检测" 0 "正确检测到篡改的JWT令牌"
    else
        print_result "JWT篡改检测" 1 "未检测到篡改的JWT令牌: HTTP $http_code"
    fi

    # 测试过期的令牌（模拟）
    local expired_token="eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJzdWIiOjEsInVzZXJuYW1lIjoidGVzdCIsImV4cCI6MTYxNzUwMDAwMCwiaWF0IjoxNjE3NDk5OTk5fQ.invalid_signature"

    response=$(curl -s -w "\n%{http_code}" \
        -X GET \
        -H "Content-Type: application/json" \
        -H "Authorization: Bearer $expired_token" \
        "$API_URL/auth/me")

    http_code=$(echo "$response" | tail -n1)

    if [ "$http_code" -eq 401 ]; then
        print_result "JWT过期检测" 0 "正确拒绝过期/无效JWT令牌"
    else
        print_result "JWT过期检测" 1 "未正确拒绝过期JWT令牌: HTTP $http_code"
    fi
}

# 测试CORS配置
test_cors_configuration() {
    print_separator
    echo "安全测试 5: CORS配置测试"

    # 测试预检请求
    response=$(curl -s -w "\n%{http_code}" \
        -X OPTIONS \
        -H "Origin: http://malicious-site.com" \
        -H "Access-Control-Request-Method: POST" \
        -H "Access-Control-Request-Headers: Content-Type" \
        "$API_URL/auth/register")

    http_code=$(echo "$response" | tail -n1)

    # 检查CORS头
    cors_headers=$(curl -s -I \
        -X OPTIONS \
        -H "Origin: http://malicious-site.com" \
        "$API_URL/auth/register" | grep -i "access-control")

    if echo "$cors_headers" | grep -q "allow-origin"; then
        # 检查是否允许恶意来源
        if echo "$cors_headers" | grep -q "malicious-site.com"; then
            print_result "CORS配置" 1 "CORS配置可能过于宽松"
        else
            print_result "CORS配置" 0 "CORS配置正确"
        fi
    else
        print_result "CORS配置" 0 "CORS头未暴露给恶意来源"
    fi
}

# 测试速率限制（基础测试）
test_rate_limiting() {
    print_separator
    echo "安全测试 6: 速率限制测试（基础）"

    # 多次快速请求登录端点
    local login_data=$(cat <<EOF
{
    "email": "rate@example.com",
    "password": "WrongPassword123!"
}
EOF
)

    local request_count=0
    local blocked_count=0

    for i in {1..10}; do
        response=$(curl -s -w "\n%{http_code}" \
            -X POST \
            -H "Content-Type: application/json" \
            -d "$login_data" \
            "$API_URL/auth/login")

        http_code=$(echo "$response" | tail -n1)

        if [ "$http_code" -eq 429 ]; then
            ((blocked_count++))
        fi
        ((request_count++))
    done

    if [ "$blocked_count" -gt 0 ]; then
        print_result "速率限制" 0 "检测到速率限制: $blocked_count/$request_count 请求被阻止"
    else
        print_result "速率限制" 1 "未检测到速率限制，可能易受暴力攻击"
    fi
}

# 测试输入验证
test_input_validation() {
    print_separator
    echo "安全测试 7: 输入验证测试"

    # 测试超长输入
    local long_username=$(printf '%*s' 500 | tr ' ' 'a')
    local long_email="${long_username:0:100}@example.com"

    local long_input_data=$(cat <<EOF
{
    "username": "$long_username",
    "email": "$long_email",
    "password": "Password123!"
}
EOF
)

    response=$(curl -s -w "\n%{http_code}" \
        -X POST \
        -H "Content-Type: application/json" \
        -d "$long_input_data" \
        "$API_URL/auth/register")

    http_code=$(echo "$response" | tail -n1)

    if [ "$http_code" -eq 400 ]; then
        print_result "输入长度验证" 0 "正确拒绝超长输入"
    else
        print_result "输入长度验证" 1 "可能未验证输入长度: HTTP $http_code"
    fi

    # 测试特殊字符
    local special_chars_data=$(cat <<EOF
{
    "username": "normaluser",
    "email": "test@example.com",
    "password": "Password123!\$%^&*()"
}
EOF
)

    response=$(curl -s -w "\n%{http_code}" \
        -X POST \
        -H "Content-Type: application/json" \
        -d "$special_chars_data" \
        "$API_URL/auth/register")

    http_code=$(echo "$response" | tail -n1)

    if [ "$http_code" -eq 200 ] || [ "$http_code" -eq 400 ]; then
        print_result "特殊字符处理" 0 "正确处理特殊字符"
    else
        print_result "特殊字符处理" 1 "处理特殊字符时出错: HTTP $http_code"
    fi
}

# 测试数据完整性
test_data_integrity() {
    print_separator
    echo "安全测试 8: 数据完整性测试"

    # 创建测试用户
    local integrity_user="integrity_$(date +%s)"
    local integrity_email="integrity_$(date +%s)@example.com"
    local integrity_password="IntegrityPass123!"

    local register_data=$(cat <<EOF
{
    "username": "$integrity_user",
    "email": "$integrity_email",
    "password": "$integrity_password"
}
EOF
)

    # 注册用户
    response=$(curl -s \
        -X POST \
        -H "Content-Type: application/json" \
        -d "$register_data" \
        "$API_URL/auth/register")

    token=$(echo "$response" | jq -r '.token')
    user_id=$(echo "$response" | jq -r '.user.id')

    if [ -z "$token" ] || [ "$token" = "null" ]; then
        print_result "数据完整性-用户创建" 1 "用户创建失败"
        return
    fi

    print_result "数据完整性-用户创建" 0 "用户创建成功"

    # 提交分数
    local score_data=$(cat <<EOF
{
    "score": 9999,
    "snake_length": 99,
    "game_duration": 999
}
EOF
)

    response=$(curl -s \
        -X POST \
        -H "Content-Type: application/json" \
        -H "Authorization: Bearer $token" \
        -d "$score_data" \
        "$API_URL/scores")

    score_id=$(echo "$response" | jq -r '.id')

    if [ -z "$score_id" ] || [ "$score_id" = "null" ]; then
        print_result "数据完整性-分数提交" 1 "分数提交失败"
        return
    fi

    print_result "数据完整性-分数提交" 0 "分数提交成功"

    # 验证数据一致性
    # 获取用户信息
    user_response=$(curl -s \
        -X GET \
        -H "Content-Type: application/json" \
        -H "Authorization: Bearer $token" \
        "$API_URL/auth/me")

    retrieved_username=$(echo "$user_response" | jq -r '.username')

    if [ "$retrieved_username" = "$integrity_user" ]; then
        print_result "数据完整性-用户检索" 0 "用户数据检索一致"
    else
        print_result "数据完整性-用户检索" 1 "用户数据不一致: $retrieved_username != $integrity_user"
    fi

    # 获取分数历史
    scores_response=$(curl -s \
        -X GET \
        -H "Content-Type: application/json" \
        -H "Authorization: Bearer $token" \
        "$API_URL/scores/history")

    found_score=$(echo "$scores_response" | jq -r ".[] | select(.id == $score_id) | .score")

    if [ "$found_score" = "9999" ]; then
        print_result "数据完整性-分数检索" 0 "分数数据检索一致"
    else
        print_result "数据完整性-分数检索" 1 "分数数据不一致"
    fi
}

# 测试授权绕过
test_authorization_bypass() {
    print_separator
    echo "安全测试 9: 授权绕过测试"

    # 创建两个用户
    local user1="user1_$(date +%s)"
    local user1_email="user1_$(date +%s)@example.com"
    local user1_password="Password123!"

    local user1_data=$(cat <<EOF
{
    "username": "$user1",
    "email": "$user1_email",
    "password": "$user1_password"
}
EOF
)

    response=$(curl -s \
        -X POST \
        -H "Content-Type: application/json" \
        -d "$user1_data" \
        "$API_URL/auth/register")

    user1_token=$(echo "$response" | jq -r '.token')
    user1_id=$(echo "$response" | jq -r '.user.id')

    # 用户2
    local user2="user2_$(date +%s)"
    local user2_email="user2_$(date +%s)@example.com"
    local user2_password="Password123!"

    local user2_data=$(cat <<EOF
{
    "username": "$user2",
    "email": "$user2_email",
    "password": "$user2_password"
}
EOF
)

    response=$(curl -s \
        -X POST \
        -H "Content-Type: application/json" \
        -d "$user2_data" \
        "$API_URL/auth/register")

    user2_token=$(echo "$response" | jq -r '.token')
    user2_id=$(echo "$response" | jq -r '.user.id')

    # 用户1提交分数
    local score_data=$(cat <<EOF
{
    "score": 5000,
    "snake_length": 50,
    "game_duration": 500
}
EOF
)

    response=$(curl -s \
        -X POST \
        -H "Content-Type: application/json" \
        -H "Authorization: Bearer $user1_token" \
        -d "$score_data" \
        "$API_URL/scores")

    score_id=$(echo "$response" | jq -r '.id')

    # 尝试用户2访问用户1的分数（应该失败）
    # 注意：当前API设计不允许直接通过ID访问他人分数
    # 这里测试用户2能否通过自己的端点看到用户1的数据

    # 用户2获取自己的分数历史
    user2_scores=$(curl -s \
        -X GET \
        -H "Content-Type: application/json" \
        -H "Authorization: Bearer $user2_token" \
        "$API_URL/scores/history")

    # 检查用户2的分数历史中是否包含用户1的分数
    user1_score_found=$(echo "$user2_scores" | jq -r ".[] | select(.id == $score_id) | .score")

    if [ -z "$user1_score_found" ]; then
        print_result "授权隔离" 0 "用户数据正确隔离"
    else
        print_result "授权隔离" 1 "用户数据未正确隔离"
    fi
}

# 运行所有安全测试
run_all_security_tests() {
    echo -e "${YELLOW}开始Snake Rust安全测试${NC}"
    echo "测试服务器: $BASE_URL"
    echo ""

    test_sql_injection
    test_xss_protection
    test_password_strength
    test_jwt_validation
    test_cors_configuration
    test_rate_limiting
    test_input_validation
    test_data_integrity
    test_authorization_bypass

    # 打印总结
    print_separator
    echo -e "${YELLOW}安全测试总结${NC}"
    echo "总测试数: $((TESTS_PASSED + TESTS_FAILED))"
    echo -e "${GREEN}通过: $TESTS_PASSED${NC}"
    echo -e "${RED}失败: $TESTS_FAILED${NC}"

    if [ $TESTS_FAILED -eq 0 ]; then
        echo -e "${GREEN}所有安全测试通过！${NC}"
        return 0
    else
        echo -e "${YELLOW}⚠️  发现安全风险！${NC}"
        echo "建议检查失败的安全测试项"
        return 1
    fi
}

# 检查依赖
check_dependencies() {
    local missing_deps=()

    if ! command -v curl &> /dev/null; then
        missing_deps+=("curl")
    fi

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

    run_all_security_tests
}

# 运行主函数
main "$@"