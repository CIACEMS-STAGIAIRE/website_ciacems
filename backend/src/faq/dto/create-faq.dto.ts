import { IsString, IsNotEmpty, IsOptional, IsInt } from 'class-validator';

export class CreateFaqDto {
  @IsString()
  @IsNotEmpty()
  question: string;

  @IsString()
  @IsNotEmpty()
  reponse: string;

  @IsOptional()
  @IsInt()
  ordre?: number;
}
