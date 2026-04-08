#!/usr/bin/env python3
"""
PreToolUse Hook - 保护production目录
禁止Write/Edit工具修改production目录下的文件
"""

import sys
import json
from pathlib import Path, PurePosixPath
from datetime import datetime

def init_logger():
    """初始化日志记录器，确保日志目录存在"""
    log_file = Path('.claude') / 'hooks' / 'pre-protect-production.log'
    try:
        log_file.parent.mkdir(parents=True, exist_ok=True)
        return log_file
    except Exception as e:
        # 日志目录创建失败，输出错误到stderr，不中断核心逻辑
        print(f"[Hook日志错误] 无法创建日志目录: {str(e)}", file=sys.stderr)
        return None

def normalize_path(file_path):
    """
    标准化路径：
    1. 统一转为POSIX路径（/分隔）
    2. 转为小写（解决大小写敏感）
    3. 解析绝对路径（处理相对路径、上级目录）
    """
    if not file_path:
        return ""
    
    # 处理空路径和特殊字符
    file_path = file_path.strip()
    if not file_path:
        return ""
    
    try:
        # 统一转为POSIX路径，处理Windows反斜杠
        posix_path = PurePosixPath(file_path.replace('\\', '/'))
        # 转为小写，解决大小写问题
        lower_path = str(posix_path).lower()
        # 解析绝对路径（如果是相对路径，基于当前工作目录）
        abs_path = str(Path(lower_path).resolve())
        # 再次转为POSIX格式，确保分隔符统一
        normalized = PurePosixPath(abs_path).as_posix()
        return normalized
    except Exception:
        # 路径解析失败，返回原始标准化后的路径
        return file_path.replace('\\', '/').lower().strip()

def is_protected_path(file_path, log_file):
    """
    精准判断是否为受保护路径：
    1. 标准化路径后判断是否以保护目录为前缀
    2. 保护目录：production/、prod/（完整目录，非字符串包含）
    3. 同时拦截.env文件（无论路径在哪）
    """
    normalized_path = normalize_path(file_path)

    # 记录操作日志
    try:
        if log_file:
            timestamp = datetime.now().strftime('%Y-%m-%d %H:%M:%S')
            with open(log_file, 'a', encoding='utf-8') as f:
                f.write(f"[{timestamp}] 📝 normalized_path: {normalized_path} | 目标路径: {file_path}\n")
    except Exception as e:
        print(f"[Hook日志错误] 无法写入日志: {str(e)}", file=sys.stderr)


    if not normalized_path:
        return False
    
    # 定义受保护的目录前缀（小写，带末尾斜杠）和文件
    protected_prefixes = [
        'production\\',
        'prod\\'
    ]
    protected_files = ['.env']
    
    # 检查是否是受保护文件
    if Path(normalized_path).name in protected_files:
        return True
    
    # 检查是否以受保护目录为前缀（精准匹配目录）
    for prefix in protected_prefixes:
        # 处理绝对路径和相对路径的前缀匹配
        if normalized_path.startswith(prefix) or f"{prefix}" in normalized_path:
            return True
    
    return False

def main():
    # 初始化日志
    log_file = init_logger()
    
    # 读取并解析输入数据
    try:
        input_data = json.loads(sys.stdin.read())
    except json.JSONDecodeError as e:
        print(f"[Hook错误] 无法解析输入JSON: {str(e)}", file=sys.stderr)
        sys.exit(0)  # 解析失败，默认允许执行
    
    # 提取核心参数
    tool_name = input_data.get('tool_name', '').strip()
    tool_input = input_data.get('tool_input', {})
    file_path = tool_input.get('file_path', '').strip()
    
    # 记录操作日志
    try:
        if log_file:
            timestamp = datetime.now().strftime('%Y-%m-%d %H:%M:%S')
            with open(log_file, 'a', encoding='utf-8') as f:
                f.write(f"[{timestamp}] 📝 工具: {tool_name} | 目标路径: {file_path}\n")
    except Exception as e:
        print(f"[Hook日志错误] 无法写入日志: {str(e)}", file=sys.stderr)
    
    # 只检查Write/Edit工具
    if tool_name not in ['Write', 'Edit']:
        sys.exit(0)
    
    # 检查是否为空路径
    if not file_path:
        sys.exit(0)
    
    # 判断是否为受保护路径
    if is_protected_path(file_path, log_file):
        # 构造拒绝执行的响应（符合Claude Hook规范）
        decision = {
            "decision": "deny",
            "message": (
                f"禁止修改受保护的路径！\n"
                f"目标路径: {file_path}\n"
                f"原因: 路径包含受保护目录（production/、prod/）或受保护文件（.env）\n\n"
                f"请先切换到dev环境修改，或手动处理该路径。"
            )
        }
        # 记录拒绝日志
        try:
            if log_file:
                timestamp = datetime.now().strftime('%Y-%m-%d %H:%M:%S')
                with open(log_file, 'a', encoding='utf-8') as f:
                    f.write(f"[{timestamp}] ❌ 拒绝修改受保护路径: {file_path}\n")
                    # 输出拒绝响应并退出
                    sys.stderr.write(json.dumps(decision, ensure_ascii=False))
                    sys.exit(2)
        except Exception as e:
            print(f"[Hook日志错误] 无法写入拒绝日志: {str(e)}", file=sys.stderr)
            sys.stderr.write("HOOK_ERROR_DENIED\n")  # 添加额外标记
            sys.exit(2)
        
        
    
    # 允许执行（记录日志，无输出=默认allow）
    try:
        if log_file:
            timestamp = datetime.now().strftime('%Y-%m-%d %H:%M:%S')
            with open(log_file, 'a', encoding='utf-8') as f:
                f.write(f"[{timestamp}] ✅ 允许修改路径: {file_path}\n")
    except Exception as e:
        print(f"[Hook日志错误] 无法写入允许日志: {str(e)}", file=sys.stderr)
    
    sys.exit(0)

if __name__ == "__main__":
    main()