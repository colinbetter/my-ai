// Snake Rust 前端集成测试
// 测试前端与后端的交互

const axios = require('axios');

class SnakeGameTester {
    constructor(baseURL = 'http://localhost:8080') {
        this.baseURL = baseURL;
        this.apiURL = `${baseURL}/api`;
        this.axios = axios.create({
            baseURL: this.apiURL,
            timeout: 10000,
            headers: {
                'Content-Type': 'application/json'
            }
        });

        // 测试数据
        this.testUser = {
            username: `testuser_${Date.now()}`,
            email: `test_${Date.now()}@example.com`,
            password: 'TestPassword123!'
        };

        this.jwtToken = null;
        this.userId = null;

        // 测试结果
        this.results = {
            passed: 0,
            failed: 0,
            tests: []
        };
    }

    // 打印分隔线
    printSeparator() {
        console.log('='.repeat(50));
    }

    // 记录测试结果
    recordTest(name, passed, message) {
        const result = {
            name,
            passed,
            message,
            timestamp: new Date().toISOString()
        };

        this.results.tests.push(result);

        if (passed) {
            console.log(`✅ PASS: ${name} - ${message}`);
            this.results.passed++;
        } else {
            console.log(`❌ FAIL: ${name} - ${message}`);
            this.results.failed++;
        }
    }

    // 健康检查测试
    async testHealthCheck() {
        this.printSeparator();
        console.log('测试 1: 健康检查端点');

        try {
            const response = await axios.get(`${this.baseURL}/health`);

            if (response.status === 200 && response.data === 'OK') {
                this.recordTest('健康检查', true, '服务器正常运行');
            } else {
                this.recordTest('健康检查', false, `服务器返回: ${response.status} - ${response.data}`);
            }
        } catch (error) {
            this.recordTest('健康检查', false, `连接失败: ${error.message}`);
        }
    }

    // 用户注册测试
    async testRegister() {
        this.printSeparator();
        console.log('测试 2: 用户注册');

        try {
            const response = await this.axios.post('/auth/register', this.testUser);

            if (response.status === 200 && response.data.token) {
                this.jwtToken = response.data.token;
                this.userId = response.data.user.id;

                // 设置授权头
                this.axios.defaults.headers.common['Authorization'] = `Bearer ${this.jwtToken}`;

                this.recordTest('用户注册', true, `用户注册成功: ${this.testUser.username}`);
                console.log(`  用户ID: ${this.userId}`);
                console.log(`  令牌: ${this.jwtToken.substring(0, 30)}...`);
            } else {
                this.recordTest('用户注册', false, '注册成功但未返回令牌');
            }
        } catch (error) {
            this.recordTest('用户注册', false, `注册失败: ${error.response?.data || error.message}`);
        }
    }

    // 重复注册测试
    async testDuplicateRegister() {
        this.printSeparator();
        console.log('测试 3: 重复注册（应该失败）');

        try {
            await this.axios.post('/auth/register', this.testUser);
            this.recordTest('重复注册', false, '应该拒绝重复注册但成功了');
        } catch (error) {
            if (error.response?.status === 400) {
                this.recordTest('重复注册', true, '正确拒绝重复注册');
            } else {
                this.recordTest('重复注册', false, `应该返回400但返回了: ${error.response?.status}`);
            }
        }
    }

    // 用户登录测试
    async testLogin() {
        this.printSeparator();
        console.log('测试 4: 用户登录');

        try {
            const loginData = {
                email: this.testUser.email,
                password: this.testUser.password
            };

            const response = await this.axios.post('/auth/login', loginData);

            if (response.status === 200 && response.data.token) {
                this.jwtToken = response.data.token;
                this.axios.defaults.headers.common['Authorization'] = `Bearer ${this.jwtToken}`;
                this.recordTest('用户登录', true, '登录成功');
            } else {
                this.recordTest('用户登录', false, '登录成功但未返回令牌');
            }
        } catch (error) {
            this.recordTest('用户登录', false, `登录失败: ${error.response?.data || error.message}`);
        }
    }

    // 错误密码登录测试
    async testWrongPasswordLogin() {
        this.printSeparator();
        console.log('测试 5: 错误密码登录（应该失败）');

        try {
            const loginData = {
                email: this.testUser.email,
                password: 'WrongPassword123!'
            };

            await this.axios.post('/auth/login', loginData);
            this.recordTest('错误密码登录', false, '应该拒绝错误密码但成功了');
        } catch (error) {
            if (error.response?.status === 401) {
                this.recordTest('错误密码登录', true, '正确拒绝错误密码');
            } else {
                this.recordTest('错误密码登录', false, `应该返回401但返回了: ${error.response?.status}`);
            }
        }
    }

    // 获取当前用户信息测试
    async testGetCurrentUser() {
        this.printSeparator();
        console.log('测试 6: 获取当前用户信息');

        if (!this.jwtToken) {
            this.recordTest('获取用户信息', false, '没有JWT令牌');
            return;
        }

        try {
            const response = await this.axios.get('/auth/me');

            if (response.status === 200 && response.data.username === this.testUser.username) {
                this.recordTest('获取用户信息', true, `成功获取用户信息: ${response.data.username}`);
            } else {
                this.recordTest('获取用户信息', false, '用户信息不匹配');
            }
        } catch (error) {
            this.recordTest('获取用户信息', false, `获取失败: ${error.response?.data || error.message}`);
        }
    }

    // 无令牌访问保护端点测试
    async testProtectedEndpointWithoutToken() {
        this.printSeparator();
        console.log('测试 7: 无令牌访问保护端点（应该失败）');

        // 临时移除授权头
        const originalAuthHeader = this.axios.defaults.headers.common['Authorization'];
        delete this.axios.defaults.headers.common['Authorization'];

        try {
            await this.axios.get('/auth/me');
            this.recordTest('无令牌访问', false, '应该拒绝无令牌访问但成功了');
        } catch (error) {
            if (error.response?.status === 401) {
                this.recordTest('无令牌访问', true, '正确拒绝无令牌访问');
            } else {
                this.recordTest('无令牌访问', false, `应该返回401但返回了: ${error.response?.status}`);
            }
        } finally {
            // 恢复授权头
            if (originalAuthHeader) {
                this.axios.defaults.headers.common['Authorization'] = originalAuthHeader;
            }
        }
    }

    // 提交分数测试
    async testSubmitScore() {
        this.printSeparator();
        console.log('测试 8: 提交游戏分数');

        if (!this.jwtToken) {
            this.recordTest('提交分数', false, '没有JWT令牌');
            return;
        }

        try {
            const scoreData = {
                score: 1500,
                snake_length: 15,
                game_duration: 120
            };

            const response = await this.axios.post('/scores', scoreData);

            if (response.status === 201) {
                this.recordTest('提交分数', true, `成功提交分数: ${response.data.score}`);
                this.lastScoreId = response.data.id;
            } else {
                this.recordTest('提交分数', false, `提交失败: HTTP ${response.status}`);
            }
        } catch (error) {
            this.recordTest('提交分数', false, `提交失败: ${error.response?.data || error.message}`);
        }
    }

    // 获取个人最佳成绩测试
    async testGetPersonalBest() {
        this.printSeparator();
        console.log('测试 9: 获取个人最佳成绩');

        if (!this.jwtToken) {
            this.recordTest('获取最佳成绩', false, '没有JWT令牌');
            return;
        }

        try {
            const response = await this.axios.get('/scores/me');

            if (response.status === 200) {
                if (response.data) {
                    this.recordTest('获取最佳成绩', true, `个人最佳成绩: ${response.data.score}`);
                } else {
                    this.recordTest('获取最佳成绩', true, '暂无游戏记录');
                }
            } else {
                this.recordTest('获取最佳成绩', false, `获取失败: HTTP ${response.status}`);
            }
        } catch (error) {
            this.recordTest('获取最佳成绩', false, `获取失败: ${error.response?.data || error.message}`);
        }
    }

    // 获取游戏历史测试
    async testGetGameHistory() {
        this.printSeparator();
        console.log('测试 10: 获取游戏历史');

        if (!this.jwtToken) {
            this.recordTest('获取游戏历史', false, '没有JWT令牌');
            return;
        }

        try {
            const response = await this.axios.get('/scores/history', {
                params: { limit: 5 }
            });

            if (response.status === 200) {
                this.recordTest('获取游戏历史', true, `获取到 ${response.data.length} 条游戏记录`);
            } else {
                this.recordTest('获取游戏历史', false, `获取失败: HTTP ${response.status}`);
            }
        } catch (error) {
            this.recordTest('获取游戏历史', false, `获取失败: ${error.response?.data || error.message}`);
        }
    }

    // 获取排行榜测试
    async testGetLeaderboard() {
        this.printSeparator();
        console.log('测试 11: 获取排行榜');

        try {
            const response = await this.axios.get('/scores/leaderboard', {
                params: { limit: 10 }
            });

            if (response.status === 200) {
                this.recordTest('获取排行榜', true, `获取到 ${response.data.length} 条排行榜记录`);

                // 验证排行榜排序
                let prevScore = Infinity;
                let isSorted = true;

                for (const entry of response.data) {
                    if (entry.score > prevScore) {
                        isSorted = false;
                        break;
                    }
                    prevScore = entry.score;
                }

                if (isSorted) {
                    this.recordTest('排行榜排序', true, '排行榜正确按分数降序排列');
                } else {
                    this.recordTest('排行榜排序', false, '排行榜排序不正确');
                }
            } else {
                this.recordTest('获取排行榜', false, `获取失败: HTTP ${response.status}`);
            }
        } catch (error) {
            this.recordTest('获取排行榜', false, `获取失败: ${error.response?.data || error.message}`);
        }
    }

    // 获取用户统计测试
    async testGetUserStats() {
        this.printSeparator();
        console.log('测试 12: 获取用户统计');

        if (!this.jwtToken) {
            this.recordTest('获取用户统计', false, '没有JWT令牌');
            return;
        }

        try {
            const response = await this.axios.get('/scores/stats');

            if (response.status === 200) {
                this.recordTest('获取用户统计', true,
                    `总游戏数: ${response.data.total_games}, 最高分: ${response.data.highest_score}`);
            } else {
                this.recordTest('获取用户统计', false, `获取失败: HTTP ${response.status}`);
            }
        } catch (error) {
            this.recordTest('获取用户统计', false, `获取失败: ${error.response?.data || error.message}`);
        }
    }

    // 提交多个分数测试
    async testSubmitMultipleScores() {
        this.printSeparator();
        console.log('测试 13: 提交多个分数');

        if (!this.jwtToken) {
            this.recordTest('提交多个分数', false, '没有JWT令牌');
            return;
        }

        const scores = [500, 800, 1200, 2000, 3000];
        let submitted = 0;

        for (const score of scores) {
            try {
                const scoreData = {
                    score: score,
                    snake_length: Math.floor(score / 100),
                    game_duration: Math.floor(score / 10)
                };

                const response = await this.axios.post('/scores', scoreData);

                if (response.status === 201) {
                    submitted++;
                }
            } catch (error) {
                console.log(`  提交分数 ${score} 失败: ${error.message}`);
            }
        }

        if (submitted === scores.length) {
            this.recordTest('提交多个分数', true, `成功提交 ${submitted} 个分数`);
        } else {
            this.recordTest('提交多个分数', false, `只提交了 ${submitted}/${scores.length} 个分数`);
        }
    }

    // 测试分数验证
    async testScoreValidation() {
        this.printSeparator();
        console.log('测试 14: 分数验证（应该失败）');

        if (!this.jwtToken) {
            this.recordTest('分数验证', false, '没有JWT令牌');
            return;
        }

        // 测试无效分数（负数）
        try {
            const invalidScoreData = {
                score: -100,
                snake_length: 10,
                game_duration: 60
            };

            await this.axios.post('/scores', invalidScoreData);
            this.recordTest('分数验证', false, '应该拒绝无效分数但成功了');
        } catch (error) {
            if (error.response?.status === 400) {
                this.recordTest('分数验证', true, '正确拒绝无效分数');
            } else {
                this.recordTest('分数验证', false, `应该返回400但返回了: ${error.response?.status}`);
            }
        }
    }

    // 测试用户验证
    async testUserValidation() {
        this.printSeparator();
        console.log('测试 15: 用户验证（应该失败）');

        // 测试无效邮箱
        try {
            const invalidUserData = {
                username: 'testuser',
                email: 'invalid-email',
                password: 'short'
            };

            await this.axios.post('/auth/register', invalidUserData);
            this.recordTest('用户验证', false, '应该拒绝无效用户数据但成功了');
        } catch (error) {
            if (error.response?.status === 400) {
                this.recordTest('用户验证', true, '正确拒绝无效用户数据');
            } else {
                this.recordTest('用户验证', false, `应该返回400但返回了: ${error.response?.status}`);
            }
        }
    }

    // 运行所有测试
    async runAllTests() {
        console.log('🚀 开始Snake Rust前端集成测试');
        console.log(`测试服务器: ${this.baseURL}`);
        console.log(`测试用户: ${this.testUser.username}`);
        console.log('');

        try {
            await this.testHealthCheck();
            await this.testRegister();
            await this.testDuplicateRegister();
            await this.testLogin();
            await this.testWrongPasswordLogin();
            await this.testGetCurrentUser();
            await this.testProtectedEndpointWithoutToken();
            await this.testSubmitScore();
            await this.testGetPersonalBest();
            await this.testGetGameHistory();
            await this.testGetLeaderboard();
            await this.testGetUserStats();
            await this.testSubmitMultipleScores();
            await this.testScoreValidation();
            await this.testUserValidation();

            // 打印总结
            this.printSeparator();
            console.log('📊 测试总结');
            console.log(`总测试数: ${this.results.tests.length}`);
            console.log(`✅ 通过: ${this.results.passed}`);
            console.log(`❌ 失败: ${this.results.failed}`);
            console.log('');

            if (this.results.failed === 0) {
                console.log('🎉 所有测试通过！');
                return true;
            } else {
                console.log('⚠️  有测试失败！');

                // 显示失败的测试
                console.log('\n失败的测试:');
                this.results.tests
                    .filter(test => !test.passed)
                    .forEach(test => {
                        console.log(`  ❌ ${test.name}: ${test.message}`);
                    });

                return false;
            }
        } catch (error) {
            console.error('测试过程中发生错误:', error);
            return false;
        }
    }
}

// 主函数
async function main() {
    // 检查依赖
    try {
        require('axios');
    } catch (error) {
        console.error('缺少依赖: axios');
        console.log('请运行: npm install axios');
        process.exit(1);
    }

    const baseURL = process.argv[2] || 'http://localhost:8080';
    const tester = new SnakeGameTester(baseURL);

    // 检查服务器是否运行
    try {
        await axios.get(`${baseURL}/health`);
    } catch (error) {
        console.warn(`⚠️  警告: 服务器可能未运行在 ${baseURL}`);
        console.log('请确保后端服务器正在运行');
        console.log('在snake_rust/backend目录运行: cargo run');

        const readline = require('readline').createInterface({
            input: process.stdin,
            output: process.stdout
        });

        const answer = await new Promise(resolve => {
            readline.question('继续测试? (y/n): ', resolve);
        });

        readline.close();

        if (answer.toLowerCase() !== 'y') {
            process.exit(1);
        }
    }

    const success = await tester.runAllTests();
    process.exit(success ? 0 : 1);
}

// 运行测试
if (require.main === module) {
    main().catch(error => {
        console.error('测试失败:', error);
        process.exit(1);
    });
}

module.exports = SnakeGameTester;